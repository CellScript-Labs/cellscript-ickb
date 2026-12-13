#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
lab=$PWD/research/v16-candidate
case "${1:-}" in
  "") [[ $# == 0 ]]; pin=compiler.rev ;;
  --fixed-hash) [[ $# == 1 ]]; pin=checker.rev ;;
  --rehearse) [[ $# == 1 ]]; pin=rehearsal.rev ;;
  --checkpoint) [[ $# == 1 ]]; pin=checkpoint.rev ;;
  *) exit 2 ;;
esac
mkdir -p target
work=$(mktemp -d "$PWD/target/v16.XXXXXXXX")
echo "Review directory $work"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
export CARGO_TARGET_DIR="$work/host" TMPDIR="$work"
checkout() {
  local repo=$1 commit=$2 dest=$3
  git init -q "$dest"
  git -C "$dest" fetch -q --depth=1 --no-tags "$repo" "$commit"
  git -C "$dest" checkout -q --detach FETCH_HEAD
  test "$(git -C "$dest" rev-parse HEAD)" = "$commit"
}
checkout "${CKB_SDK_REPO:-https://github.com/nervosnetwork/ckb-sdk-rust.git}" \
  "$(cat research/logic-admission/sdk.rev)" "$work/ckb-sdk-rust"
checkout "${CELLSCRIPT_REPO:-https://github.com/CellScript-Labs/CellScript.git}" \
  "$(cat "$lab/$pin")" "$work/compiler"
cd "$work/compiler"
reference=$(git rev-parse HEAD:tests/benchmarks)
test "$reference" = 9120a799eec0636f863fc11617a6e5f37bae1505
checkout "${BENCHMARK_REPO:-https://github.com/CellScript-Labs/cellscript-ickb-equivalence.git}" \
  "$reference" "$PWD/tests/benchmarks"
suite=(cargo test --locked -p cellscript --test ickb_diff)
"${suite[@]}" measurement:: -- --test-threads=1 | tee "$work/unit.log"
grep -Fq 'test result: ok. 4 passed' "$work/unit.log"
measure() {
  local mode=$1 log="$work/$2.log" path runner
  "${suite[@]}" measurement::export_candidate_matrix -- --ignored --exact \
    --nocapture --test-threads=1 2>&1 | tee "$log"
  grep -Fq 'test result: ok. 1 passed' "$log"
  path=$(sed -n 's/.*unapproved candidate: //p' "$log")
  test -f "$path"
  runner=$(find "$CARGO_TARGET_DIR/debug/deps" -type f -name 'ickb_diff-*' -perm -100)
  test -x "$runner"
  node "$work/review/candidate/check.mjs" "$mode" "$PWD" "$runner" "$log" "$(dirname "$path")"
}
mkdir -p "$work/review/candidate" "$work/review/receipt-order"
cp "$lab/$pin" "$work/review/candidate/compiler.rev"
cp "$lab/../candidate/check.mjs" "$work/review/candidate/"
cp "$lab/../receipt-order/report.json" "$work/review/receipt-order/"
measure clean one
measure clean two
test "$(find target/ickb-candidates -name provenance.json -type f | wc -l)" -eq 2
test -z "$(git status --porcelain=v1 --untracked-files=all --ignore-submodules=none)"
node "$lab/record.mjs" target/ickb-candidates/measured-* "$@"

if [[ $pin == rehearsal.rev || $pin == checkpoint.rev ]]; then
  # Both suites must fail. Compare the failing assertions in a disposable
  # checkout and leave the benchmark submodule at its original contents.
  diagnose() {
    local status=0
    "${suite[@]}" -- --test-threads=1 >"$work/$1.log" 2>&1 || status=$?
    test "$status" = 101
  }
  matrix=tests/benchmarks/ickb_diff/matrix.json
  candidate=$(sed -n 's/.*unapproved candidate: //p' "$work/one.log")
  diagnose historical
  cp "$matrix" "$work/untouched.json"
  (
    trap 'cp "$work/untouched.json" "$matrix"' EXIT
    cp "$candidate" "$matrix"
    diagnose rehearsal
  )
  cmp "$matrix" "$work/untouched.json"
  test -z "$(git status --porcelain=v1 --untracked-files=all --ignore-submodules=none)"
  node "$lab/rehearsal.mjs" "$matrix" "$candidate" "$work/historical.log" "$work/rehearsal.log" "$lab/$pin"
fi
