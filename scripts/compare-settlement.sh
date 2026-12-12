#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/prepare.sh
./.deps/nervina/scripts/reference.sh
cargo test --locked --test settlement settlement_bundle -- --exact --test-threads=1
cargo test --locked --test settlement compare_lock_replacements -- --ignored --exact --test-threads=1 | tee target/replacements.log
grep -Fq 'test result: ok. 1 passed;' target/replacements.log
cargo test --locked --manifest-path node/Cargo.toml
cargo test --locked --manifest-path node/Cargo.toml receipts::archived_group_costs -- --ignored --exact --nocapture | tee target/archived-costs.log
grep -Fq 'test result: ok. 1 passed;' target/archived-costs.log
