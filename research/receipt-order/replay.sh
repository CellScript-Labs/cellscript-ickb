#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
lab=$PWD/research/receipt-order
mkdir -p target
work=$(mktemp -d "$PWD/target/receipt-order.XXXXXXXX")
echo "Review directory $work"
previous=80707f96fd1f37872f2dba81839d91ddf4a27bab
current=b52e7e27804424cbd42f3ed31f51051c5a4ad73a
probe=b0b241c5de2a4c0d29aafe7256dd378457054339
reference=9120a799eec0636f863fc11617a6e5f37bae1505
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
fetch() {
  local repo=$1 commit=$2 dest=$3
  git init --bare -q "$work/$commit.git"
  git -C "$work/$commit.git" fetch -q --depth=1 --no-tags "$repo" "$commit"
  mkdir -p "$dest"
  git -C "$work/$commit.git" archive "$commit" | tar -xf - -C "$dest"
}
compiler=${CELLSCRIPT_REPO:-https://github.com/CellScript-Labs/CellScript.git}
fetch "${CKB_SDK_REPO:-https://github.com/nervosnetwork/ckb-sdk-rust.git}" "$(cat research/logic-admission/sdk.rev)" "$work/ckb-sdk-rust"
fetch "${BENCHMARK_REPO:-https://github.com/CellScript-Labs/cellscript-ickb-equivalence.git}" "$reference" "$work/benchmark"
fetch "$compiler" "$probe" "$work/probe"
fetch "$compiler" "$previous" "$work/previous"
fetch "$compiler" "$current" "$work/current"
cd "$work"
file=tests/ickb_diff/deposit_and_mint_execution.rs
cmp "previous/$file" "current/$file"
diff -qr current/src probe/src
diff -qr current/crates probe/crates
for arm in previous current; do
  cp "probe/$file" "$arm/$file"
  cp -R benchmark/. "$arm/tests/benchmarks/"
done
(
  cd previous
  cargo test --locked -p cellscript --test ickb_diff -- --nocapture --test-threads=1
) >previous.log 2>&1 || { tail -25 previous.log; exit 1; }
grep -F 'test result: ok. 222 passed; 0 failed; 1 ignored;' previous.log
(
  cd current
  cargo test --locked -p cellscript --test ickb_diff measurement::export_candidate_matrix \
    -- --ignored --exact --nocapture --test-threads=1
) >current.log 2>&1 || { tail -25 current.log; exit 1; }
grep -F 'test result: ok. 1 passed;' current.log
cp benchmark/ickb_diff/matrix.json 036.json
cp current/target/ickb-candidates/measured-*/matrix.json groups.json
node "$lab/check.mjs" >report.json
cmp "$lab/report.json" report.json
echo "Reproduced both Type exits and all 187 stable observations in $work"
