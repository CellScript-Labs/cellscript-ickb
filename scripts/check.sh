#!/usr/bin/env bash
set -euo pipefail
unset ICKB_LOGIC_NO_INLINE_ELF
cd "$(dirname "$0")/.."
./scripts/prepare.sh
cargo run --locked
cargo test --locked --tests -- --test-threads=1
cargo test --locked --test ickb_diff measurement::export_candidate_matrix -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee target/export.log
candidate=$(sed -n 's/^.*unapproved candidate: //p' target/export.log)
jq -en --arg commit "$(cat compiler.rev)" --slurpfile a tests/benchmarks/ickb_diff/matrix.json --slurpfile b "$candidate" '
  def stable: .rows | map(del(.execution.transaction_context_sha256)) | sort_by(.scenario);
  ($b[0].equivalence_evidence.cellscript_source_commit == $commit) and
  ($b[0].equivalence_status == "NOT_PROVEN") and ($b[0].production_equivalence_claim == false)
  and ($b[0].rows | length == 187) and (($a[0] | stable) == ($b[0] | stable))'
