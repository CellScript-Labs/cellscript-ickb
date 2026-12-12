#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/failure-abi"
compiler=$(realpath "${1:?supply a clean CellScript checkout}")
mode=${2:---candidate}
case "$mode" in
    --control) patch=control; arm=control ;;
    --candidate|--live) patch=harness; arm=candidate ;;
    *) echo "Choose --control, --candidate or --live" >&2; exit 2 ;;
esac
(cd "$lab" && sha256sum --check SHA256SUMS)
test -f "$compiler/crates/cellscript-artifact-checker/Cargo.toml"
pin=$(git -C "$compiler" rev-parse HEAD)
test -z "$(git -C "$compiler" status --porcelain --untracked-files=normal)"
printf 'Compiler %s, reference %s\n' "$pin" "$(cat "$lab/compiler.rev")"
if [[ "$mode" == --live ]]; then
    : "${CKB_BIN:?provide a pinned CKB executable}"
    export CKB_BIN=$(realpath "$CKB_BIN")
    ./scripts/prepare.sh --node
else
    ./scripts/prepare.sh
fi
if [[ "$arm" == candidate && ! -f .deps/nervina/target/dex-lock ]]; then
    ./.deps/nervina/scripts/reference.sh
fi
mkdir -p target
trial=$(mktemp -d "$root/target/failure-abi.XXXXXXXX")
echo "Trial $trial"
base=$(cat "$lab/baseline.rev")
git cat-file -e "$base^{commit}"
git archive "$base" | tar -x -C "$trial"
cd "$trial"
git init --quiet
git apply --unidiff-zero --check "$lab/$patch.patch"
git apply --unidiff-zero "$lab/$patch.patch"
# Archive timestamps can cause stale Cargo reuse across different trials.
export CARGO_TARGET_DIR="$trial/target"
mkdir -p .deps target
ln -s "$compiler" .deps/cellscript
for dep in "$root"/.deps/*; do
    case "${dep##*/}" in cellscript|nervina) continue ;; esac
    ln -s "$dep" .deps/
done
ln -s "$root/tests/benchmarks" tests/benchmarks
cp "$lab/$arm/"*.json docs/
if [[ "$arm" == candidate ]]; then
    cp -R "$lab/source/." .
    cp "$lab/report.json" docs/failure-report.json
fi
cargo run --locked
cargo test --locked --test pair --test match_order -- --test-threads=1
for corpus in pair match; do
    cmp "target/$corpus.json" "$lab/$arm/$corpus.json"
done
if [[ "$arm" == control ]]; then exit 0; fi
cmp target/wide.json "$lab/candidate/wide.json"
mkdir -p .deps/nervina/{src,target,docs}
cp "$lab/composition/order.cell" .deps/nervina/src/
cp "$root/.deps/nervina/target/dex-lock" .deps/nervina/target/
cp "$root/.deps/nervina/docs/orders.json" .deps/nervina/docs/
cargo test --locked --test settlement settlement_bundle -- --exact --test-threads=1
cmp target/settlement/portable.json docs/settlement.json
cargo test --locked --test settlement compare_lock_replacements -- --ignored --exact --test-threads=1
cmp target/settlement/replacements.json docs/replacements.json
# Node tests use the signed harness and deployment identities from this arm.
# The settlement receipt verifier also consumes the mapped ProtocolBundle.
git apply --unidiff-zero --check "$lab/node.patch"
git apply --unidiff-zero "$lab/node.patch"
if [[ "$mode" == --live ]]; then
    export RUN_DIR=$(mktemp -d "$PWD/target/fresh.XXXXXXXX")
    cargo run --locked --manifest-path node/Cargo.toml
    cp "$RUN_DIR"/signed*.json docs/
    echo "Fresh node output $RUN_DIR"
else
    cp "$lab"/signed*.json docs/
fi
cargo test --locked --manifest-path node/Cargo.toml -- --test-threads=1 | tee target/receipt.log
grep -Fq 'test result: ok. 2 passed; 0 failed;' target/receipt.log
