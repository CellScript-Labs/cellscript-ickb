#!/usr/bin/env bash
# Replay the archived review receipts or run the same programs on a fresh local chain.
set -euo pipefail
cd "$(dirname "$0")/.."
compiler=${1:?Pass an independent compiler checkout containing commit 3ebcd53b}
mode=${2:---saved}
case "$mode" in --saved|--live) ;; *) echo 'Expected --saved or --live' >&2; exit 2 ;; esac
root=$PWD
mkdir -p target
log=$(mktemp "$root/target/review-modes.XXXXXXXX")
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/assurance-build}"
./scripts/review-modes.sh "$compiler" | tee "$log"
dir=$(sed -n 's/^Isolated review directory //p' "$log")
test -f "$dir/target/settlement/modes.json"
./.deps/nervina/scripts/reference.sh
mkdir -p "$dir/node" "$dir/.deps/nervina/target"
cp -R node/src node/Cargo.toml node/ckb.rev "$dir/node/"
cp composition/review/node.lock "$dir/node/Cargo.lock"
cp .deps/nervina/target/dex-lock "$dir/.deps/nervina/target/"
# The synthetic review has already checked its full results against modes.json.
# The public original hashes stay fixed. The translated expectations must use
# the measured 3ebcd53b groups, including the different DEX program.
jq --slurpfile review "$dir/modes.json" '.[3].cases[0].groups = $review[0].groups' \
  docs/replacements.json > "$dir/docs/replacements.json"
if [[ $mode == --live ]]; then
  ./scripts/prepare.sh --node
  if [[ -z ${CKB_BIN:-} ]]; then
    (cd .deps/ckb && unset CARGO_TARGET_DIR && cargo +1.95.0 build --locked --bin ckb)
    CKB_BIN="$root/.deps/ckb/target/debug/ckb"
  fi
  CKB_BIN=$(realpath "$CKB_BIN")
  export CKB_BIN
  ln -s "$root/.deps/ckb" "$dir/.deps/ckb"
  RUN_DIR=$(mktemp -d "$dir/target/chain.XXXXXXXX")
  export RUN_DIR
  (cd "$dir" && cargo run --locked --manifest-path node/Cargo.toml)
  cp "$RUN_DIR/signed.json" "$dir/docs/"
else
  cp composition/review/signed.json "$dir/docs/"
fi
cd "$dir"
cargo test --locked --manifest-path node/Cargo.toml | tee receipts.log
grep -Fq 'test result: ok. 2 passed;' receipts.log
if [[ $mode == --live ]]; then
  cmp "$RUN_DIR/settlement.mol" target/receipt-replay/settlement.mol
  cmp "$RUN_DIR/bundle-input.json" target/receipt-replay/bundle-input.json
fi
cargo test --locked --test review review_committed_settlement -- --exact --nocapture | tee admission.log
grep -Fq 'test result: ok. 1 passed;' admission.log
if [[ $mode == --saved ]]; then
  cmp "$root/composition/review/signed-modes.json" target/receipt-replay/modes.json
  cmp "$root/composition/review/signed-recipe.json" target/receipt-replay/recipe.json
fi
printf 'Admission record %s\n' "$dir/target/receipt-replay/modes.json"
