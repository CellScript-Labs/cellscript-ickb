#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../../.." && pwd)
: "${CELLC:?use the absolute path to cellc built at signed/compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
case "${1:-}" in
  '') (cd "$lab" && sha256sum --check receipts.sha256) ;;
  --fresh) : "${CKB_BIN:?supply the absolute path to the local node built at node/ckb.rev}"
    [[ "$CKB_BIN" = /* && -x "$CKB_BIN" ]] ;;
  *) echo 'usage: replay.sh [--fresh]' >&2; exit 2 ;;
esac
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/signed-v16.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
ln -s "$repo/.deps" .deps
test "$(git -C .deps/cellscript rev-parse HEAD)" = "$(cat compiler.rev)"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/signed-v16-cargo"}
export ARTIFACT_DIR="$stage/target/compiled"
mkdir -p target
args=()
node research/authoring-v16/verify.mjs
test "$(git -C "$repo/tests/benchmarks" rev-parse HEAD)" = 9120a799eec0636f863fc11617a6e5f37bae1505
ln -s "$repo/tests/benchmarks" tests/benchmarks
mkdir -p target/artifacts
cp "$ARTIFACT_DIR/src_logic.cell-verify.elf" target/artifacts/logic.elf
sed -i 's/9d1ca6a9ff685c68c5be1a45254406d8e59bfba44554273c6219853e3712bf45/d7118bce2b8f41a96581d5208aca0e48bc9fd85c0394fbedca3b1f2081f6c5e3/' node/src/logic.rs
args=(--logic)
sha256sum --check "$lab/programs.sha256"
if [[ ${1:-} == --fresh ]]; then
  test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
  RUN_DIR=$(mktemp -d "$repo/target/v16-receipts.XXXXXXXX")
  export RUN_DIR
  printf 'Disposable private chain and receipts in %s\n' "$RUN_DIR"
  cargo run --locked --manifest-path node/Cargo.toml -- "${args[@]}"
else
  export RUN_DIR="$stage/receipts"
  mkdir "$RUN_DIR"
  cp "$lab/"*.json "$RUN_DIR/"
fi
CHECK_FRESH_NODE="${1:-}" node --input-type=module <<'JS'
import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const read = p => readFileSync(p, 'utf8');
for (const file of ['signed-logic.json']) {
  const report = JSON.parse(read(process.env.RUN_DIR + '/' + file));
  assert.equal(report.revision, read('node/ckb.rev').trim());
  const sha = process.env.CHECK_FRESH_NODE
    ? createHash('sha256').update(readFileSync(process.env.CKB_BIN)).digest('hex')
    : '1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b';
  assert.equal(report.binary_sha256, '0x' + sha);
}
JS
export LOGIC_RECEIPT="$RUN_DIR/signed-logic.json"
cargo test --locked --manifest-path node/Cargo.toml logic::verification::fresh -- --ignored --exact --nocapture --test-threads=1 | tee replay.log
grep -Fq 'test result: ok. 1 passed; 0 failed;' replay.log
