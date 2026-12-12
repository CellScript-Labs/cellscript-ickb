#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Only the temporary runner changes its expected Logic ELF digest.
set -euo pipefail
candidate=$(realpath "${1:?supply the independent development compiler Logic ELF}")
CKB_BIN=$(realpath "${CKB_BIN:?set CKB_BIN to the pinned local CKB executable}")
export CKB_BIN
cd "$(dirname "$0")/../.."
./scripts/prepare.sh --node
archive="$PWD/research/logic-candidate/signed-logic.json"
digest=a3378f25971e0010cdc3e0bd51a203d3461ec9841cf7a80e5bee5e9cbc160cc6
release=9d1ca6a9ff685c68c5be1a45254406d8e59bfba44554273c6219853e3712bf45
test "$(sha256sum "$candidate" | cut -d' ' -f1)" = "$digest"
mkdir -p target
work=$(mktemp -d "$PWD/target/logic-candidate.XXXXXXXX")
printf 'Candidate trial %s\n' "$work"
mkdir -p "$work"/{node,docs,tests,target/artifacts}
cp -r node/{Cargo.toml,Cargo.lock,src,ckb.rev} "$work/node/"
cp docs/{signed-logic,signed,replacements}.json "$work/docs/"
ln -s "$PWD/.deps" "$work/.deps"
ln -s "$PWD/tests/benchmarks" "$work/tests/benchmarks"
cp "$candidate" "$work/target/artifacts/logic.elf"
cd "$work"
grep -q "$release" node/src/logic.rs
sed -i "s/$release/$digest/g" node/src/logic.rs
# Give this temporary executable a separate Cargo output name.
sed -i 's/^name = "ickb-signed-replay"$/name = "ickb-candidate-trial"/' node/Cargo.{toml,lock}
export RUN_DIR="$work"
cargo run --locked --manifest-path node/Cargo.toml -- --logic 2>&1 | tee run.log
for trial in archive fresh; do
  if [[ "$trial" == archive ]]; then
    export LOGIC_RECEIPT="$archive"
  else
    export LOGIC_RECEIPT="$work/signed-logic.json"
  fi
  cargo test --locked --manifest-path node/Cargo.toml logic::verification::fresh -- --ignored --exact --nocapture 2>&1 | tee "$trial.log"
  grep -Fq 'test result: ok. 1 passed;' "$trial.log"
done
