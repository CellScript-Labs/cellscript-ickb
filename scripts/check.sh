#!/usr/bin/env bash
set -euo pipefail
unset ICKB_LOGIC_NO_INLINE_ELF
cd "$(dirname "$0")/.."
./scripts/prepare.sh
cargo run --locked
cargo test --locked --tests -- --test-threads=1
cargo test --locked --test ickb_diff measurement::export_candidate_matrix -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee target/export.log
candidate=$(sed -n 's/^.*unapproved candidate: //p' target/export.log)
node scripts/check-differential.mjs "$candidate"
