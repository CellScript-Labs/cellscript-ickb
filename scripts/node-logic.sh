#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/.."
unset ICKB_LOGIC_NO_INLINE_ELF
case "${1:-}" in
  "") mode=--logic; receipt=signed-logic.json ;;
  --withdrawal) mode=--logic-withdrawal; receipt=signed-withdrawal.json ;;
  --withdrawal-data2) mode=--logic-withdrawal-data2; receipt=signed-withdrawal-data2.json ;;
  --maturity) mode=--logic-maturity; receipt=signed-maturity.json ;;
  --maturity-data2) mode=--logic-maturity-data2; receipt=signed-maturity-data2.json ;;
  *) echo "Usage: $0 [--withdrawal|--withdrawal-data2|--maturity|--maturity-data2]" >&2; exit 2 ;;
esac
./scripts/prepare.sh --node
cargo run --locked
if [[ -z ${CKB_BIN:-} ]]; then
  ckb_target="$PWD/target/logic-ckb"
  (cd .deps/ckb && cargo +1.95.0 build --locked --target-dir "$ckb_target" --bin ckb)
  CKB_BIN="$PWD/target/logic-ckb/debug/ckb"
fi
export CKB_BIN
RUN_DIR=$(mktemp -d "$PWD/target/logic-node.XXXXXXXX")
export RUN_DIR
printf 'Logic evidence directory %s\n' "$RUN_DIR"
cargo run --locked --manifest-path node/Cargo.toml -- "$mode"
export LOGIC_RECEIPT="$RUN_DIR/$receipt"
cargo test --locked --manifest-path node/Cargo.toml logic::verification:: -- --ignored --nocapture --test-threads=1 2>&1 | tee "$RUN_DIR/checks.log"
grep -Fq 'test result: ok. 3 passed;' "$RUN_DIR/checks.log"
