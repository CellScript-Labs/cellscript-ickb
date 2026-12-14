#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
lab=research/logic-admission
compiler=$(realpath "${1:?supply the CellScript checkout containing the research revision}")
source research/baseline/snapshot.sh
stage_historical_logic
if [[ ! -f target/artifacts/logic.elf || ! -f target/artifacts/logic.elf.meta.json ||
      ! -f tests/benchmarks/ickb_diff/original_binaries/xudt ]]; then
    ./scripts/prepare.sh
    CARGO_TARGET_DIR="$PWD/target" cargo run --locked
fi
sdk=$(realpath "${2:-.deps/ckb-sdk-rust}")
"$lab/prepare.sh" "$compiler" "$sdk"
export CARGO_TARGET_DIR="$PWD/target/logic-admission"
export SDK_CLI="$CARGO_TARGET_DIR/debug/examples/cellc"
cargo build --locked --manifest-path "$lab/Cargo.toml" --bins --examples
for profile in logic withdrawal withdrawal-data2; do
    "$CARGO_TARGET_DIR/debug/ickb-logic-admission" "$profile"
    cmp "$lab/$profile.json" "target/logic-review-$profile/evidence.json"
done
node "$lab/check.mjs"
cmp "$lab/proof.json" target/logic-proof.json
echo "Reproduced both Data2 Type transactions and the Data1, Lock and external-only refusals."
