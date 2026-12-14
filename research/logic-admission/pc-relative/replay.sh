#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../../.."
source research/baseline/snapshot.sh
stage_historical_logic
root=$PWD
lab=research/logic-admission
trial=$lab/pc-relative
mode=${1:---saved}
case "$mode" in
  --fresh) export CKB_BIN="$(realpath "${CKB_BIN:?set CKB_BIN to the pinned local CKB executable}")" ;;
  --saved) ;;
  *) echo "Usage: $0 [--saved|--fresh]" >&2; exit 2 ;;
esac
./scripts/prepare.sh --node
pin=$(cat "$trial/compiler.rev")
[[ "$pin" =~ ^[[:xdigit:]]{40}$ ]]
work="$root/target/pc-relative-$pin"
stage="$work/$lab"
mkdir -p "$stage/dual" "$work"/{node,docs,tests,src,target/dual-package/src}
compiler=${CELLSCRIPT_REPO:-"$work/compiler.git"}
if [[ -z ${CELLSCRIPT_REPO:-} ]]; then
  if [[ ! -d "$compiler" ]]; then git init -q --bare "$compiler"; fi
  if ! git -C "$compiler" cat-file -e "$pin^{commit}" 2>/dev/null; then
    git -C "$compiler" fetch --no-tags --depth 1 https://github.com/CellScript-Labs/CellScript.git "$pin"
  fi
fi
cp "$lab"/{Cargo.toml,Cargo.lock,sdk.rev,prepare.sh} "$stage/"
cp -R "$lab"/{src,examples,package} "$stage/"
for dir in "$work" "$stage" "$stage/dual"; do cp "$trial/compiler.rev" "$dir/"; done
cp "$lab"/dual/Cell.{toml,lock} "$stage/dual/"
cp "$lab"/dual/Cell.{toml,lock} "$work/target/dual-package/"
cp src/logic.cell "$work/src/"
cp src/logic.cell "$work/target/dual-package/src/main.cell"
cp -R node/{Cargo.toml,Cargo.lock,src,ckb.rev} "$work/node/"
cp docs/{signed-logic,signed,replacements}.json "$work/docs/"
ln -sfn "$root/.deps" "$work/.deps"
ln -sfn "$root/tests/benchmarks" "$work/tests/benchmarks"
"$stage/prepare.sh" "$compiler" "$root/.deps/ckb-sdk-rust"
cd "$work"
cargo build --locked --manifest-path "$stage/Cargo.toml" --target-dir "$work/cargo" --bins --examples
export SDK_CLI="$work/cargo/debug/examples/cellc"
(cd target/dual-package && "$SDK_CLI" build --artifact logic --artifact-assurance independent --frozen --environment dev --deny-fail-closed)

# The archived runner pins Logic by hash. Only its isolated copy uses the new ELF.
old=a3378f25971e0010cdc3e0bd51a203d3461ec9841cf7a80e5bee5e9cbc160cc6
digest=d7118bce2b8f41a96581d5208aca0e48bc9fd85c0394fbedca3b1f2081f6c5e3
echo "$digest  target/dual-package/build/main.elf" | sha256sum -c -
grep -Fq "$old" node/src/logic.rs
sed -i "s/$old/$digest/g" node/src/logic.rs
cp "$root/docs/logic-upstream.json" docs/
cp "$root/$lab/withdrawal-data2.json" "$stage/"
cp "$root/$lab/dual/check.mjs" "$stage/dual/"
mkdir -p "$stage/dual/repeat"
replay() {
  local name=$1 archive=$2 destination=$3
  if [[ "$mode" == --fresh ]]; then
    RUN_DIR=$(mktemp -d "$work/$name.XXXXXXXX")
    export RUN_DIR
    cargo run --locked --manifest-path node/Cargo.toml -- --logic-dual-data2
    cp "$RUN_DIR/signed-dual-data2.json" "$destination"
  else
    cp "$archive/signed-dual-data2.json" "$destination"
  fi
  export LOGIC_RECEIPT="$destination"
  cargo test --locked --manifest-path node/Cargo.toml logic::verification::fresh -- --ignored --exact --nocapture 2>&1 | tee "$name.log"
  grep -Fq 'test result: ok. 1 passed;' "$name.log"
  sed -n 's/^LOGIC_GROUP //p' "$name.log" >"target/logic-$name-groups.jsonl"
  if [[ "$mode" == --saved ]]; then
    cmp "$archive/groups.jsonl" "target/logic-$name-groups.jsonl"
  fi
}
replay dual "$root/$trial" "$work/docs/signed-dual-data2.json"
replay repeat "$root/$trial/repeat" "$stage/dual/repeat/signed-dual-data2.json"
"$work/cargo/debug/ickb-logic-admission" dual-data2
node "$stage/dual/check.mjs"
if [[ "$mode" == --saved ]]; then
  cmp "$root/$trial/evidence.json" target/logic-review-dual-data2/evidence.json
fi
printf 'Both Logic trials verified in %s\n' "$work"
