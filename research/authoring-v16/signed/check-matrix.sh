#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../../.." && pwd)
: "${CELLSCRIPT_SOURCE:?use the absolute path to the compiler checkout at signed/compiler.rev}"
cd "$CELLSCRIPT_SOURCE"
test "$(git rev-parse HEAD)" = "$(cat "$lab/compiler.rev")"
test "$(git -C tests/benchmarks rev-parse HEAD)" = "$(git rev-parse HEAD:tests/benchmarks)"
test -z "$(git status --porcelain --ignore-submodules=none)"
mkdir -p "$repo/target"
work=$(mktemp -d "$repo/target/matrix-v16.XXXXXXXX")
mkdir "$work/candidate" "$work/receipt-order"
cp "$repo/research/candidate/check.mjs" "$work/candidate/"
cp "$lab/compiler.rev" "$work/candidate/"
cp "$repo/research/receipt-order/report.json" "$work/receipt-order/"
log=$work/export.log
cargo test --locked -p cellscript --test ickb_diff measurement::export_candidate_matrix \
  -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$log"
candidate=$(sed -n 's/.*unapproved candidate: //p' "$log")
runner=$(sed -n 's/.*Running tests\/ickb_diff.rs (\(.*\))$/\1/p' "$log")
test -x "$runner"
test -s "$candidate"
node "$work/candidate/check.mjs" clean "$PWD" "$runner" "$log" "$(dirname "$candidate")"
