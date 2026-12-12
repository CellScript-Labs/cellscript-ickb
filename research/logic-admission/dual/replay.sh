#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../../.."
lab=research/logic-admission
dual="$lab/dual"
root="$PWD"
./scripts/prepare.sh --node
pin=$(cat "$dual/compiler.rev")
[[ "$pin" =~ ^[[:xdigit:]]{40}$ ]]
build="$root/target/dual-build-$pin"
stage="$build/$lab"
mkdir -p "$stage/dual"
if [[ $# -gt 0 ]]; then
  compiler=$(realpath "$1")
else
  compiler="$build/compiler.git"
  if [[ ! -d "$compiler" ]]; then git init -q --bare "$compiler"; fi
  if ! git -C "$compiler" cat-file -e "$pin^{commit}" 2>/dev/null; then
    git -C "$compiler" fetch --no-tags --depth 1 https://github.com/CellScript-Labs/CellScript.git "$pin"
  fi
fi
# Keep the historical compiler and its target directory independent of this trial.
cp "$lab"/{Cargo.toml,Cargo.lock,sdk.rev,prepare.sh} "$stage/"
cp "$dual/compiler.rev" "$stage/compiler.rev"
cp "$dual/compiler.rev" "$stage/dual/compiler.rev"
cp -R "$lab/src" "$lab/examples" "$stage/"
"$stage/prepare.sh" "$compiler" "$root/.deps/ckb-sdk-rust"
cargo build --locked --manifest-path "$stage/Cargo.toml" --target-dir "$build/cargo" --bins --examples
export SDK_CLI="$build/cargo/debug/examples/cellc"
mkdir -p target/dual-package/src
cp "$dual"/Cell.{toml,lock} target/dual-package/
cp src/logic.cell target/dual-package/src/main.cell
(cd target/dual-package && "$SDK_CLI" build --artifact logic --artifact-assurance independent --frozen --environment dev --deny-fail-closed)
"$build/cargo/debug/ickb-logic-admission" dual-data2
cmp "$dual/evidence.json" target/logic-review-dual-data2/evidence.json
replay_groups() {
  local trial=$1
  export LOGIC_RECEIPT=$2
  cargo test --locked --manifest-path node/Cargo.toml logic::verification::fresh -- --ignored --exact --nocapture 2>&1 | tee "target/$trial-costs.log"
  grep -Fq 'test result: ok. 1 passed;' "target/$trial-costs.log"
  sed -n 's/^LOGIC_GROUP //p' "target/$trial-costs.log" >"target/logic-$trial-groups.jsonl"
}
replay_groups dual "$root/docs/signed-dual-data2.json"
cmp "$dual/groups.jsonl" target/logic-dual-groups.jsonl
replay_groups repeat "$root/$dual/repeat/signed-dual-data2.json"
node "$dual/check.mjs"
echo 'Verified both SDKs, the three concrete Logic groups, external-only refusal and two sets of six VM traces.'
