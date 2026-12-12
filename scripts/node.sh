#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/compare-settlement.sh
./scripts/prepare.sh --node
if [[ -z ${CKB_BIN:-} ]]; then
  (cd .deps/ckb && unset CARGO_TARGET_DIR && cargo +1.95.0 build --locked --bin ckb)
  CKB_BIN="$PWD/.deps/ckb/target/debug/ckb"
fi
export CKB_BIN
RUN_DIR=$(mktemp -d "$PWD/target/devnet.XXXXXXXX")
export RUN_DIR
printf 'Local evidence directory %s\n' "$RUN_DIR"
cargo run --locked --manifest-path node/Cargo.toml
SETTLEMENT_RECEIPT="$RUN_DIR/signed.json" cargo test --locked --manifest-path node/Cargo.toml receipts::independent_chain -- --ignored --exact --nocapture | tee "$RUN_DIR/settlement-costs.log"
grep -Fq 'test result: ok. 1 passed;' "$RUN_DIR/settlement-costs.log"
