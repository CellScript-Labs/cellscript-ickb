#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide a compiler clone containing compiler.rev}")
sdk=$(realpath "${2:?provide a CKB SDK clone containing research/logic-admission/sdk.rev}")
: "${CELLC:?provide an absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/dual-sdk.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
base=research/authoring-v16
signed=research/authoring-v16/signed
(cd "$signed" && sha256sum --check receipts.sha256)
driver=research/logic-admission
deps=target/logic-deps
mkdir -p "$deps"/{cellscript,ckb-sdk-rust} target
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -x -C "$deps/cellscript"
git -C "$sdk" archive "$(cat "$driver/sdk.rev")" | tar -x -C "$deps/ckb-sdk-rust"
cp "$lab/compiler.rev" "$driver/compiler.rev"
cp "$lab/compiler.rev" compiler.rev
export ARTIFACT_DIR="$stage/target/compiled"
node "$base/verify.mjs"
cp -R "$base/source/." ./
cp "$lab/package.lock" research/logic-admission/package/Cell.lock
mkdir -p target/artifacts target/admission-review
test "$(git -C "$repo/tests/benchmarks" rev-parse HEAD)" = 9120a799eec0636f863fc11617a6e5f37bae1505
ln -s "$repo/tests/benchmarks" tests/benchmarks
cp "$ARTIFACT_DIR/src_logic.cell-verify.elf" target/artifacts/logic.elf
sed 's@  target/admission-review/@  target/artifacts/@' "$signed/programs.sha256" | sha256sum --check
cp "$signed/signed-logic.json" docs/
export SDK_CLI="$CELLC" CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/dual-sdk-cargo"}
cp "$lab/dual.lock" "$driver/dual/Cell.lock"
cp "$lab/compiler.rev" "$driver/dual/compiler.rev"
cargo run --locked --manifest-path "$driver/Cargo.toml" -- logic
node "$lab/binding.mjs"
cmp target/logic-review-logic/evidence.json "$lab/evidence.json"

mkdir -p target/dual-package/src
cp "$driver/dual"/Cell.{toml,lock} target/dual-package/
cp src/logic.cell target/dual-package/src/main.cell
(cd target/dual-package && "$CELLC" build --artifact logic --artifact-assurance independent --frozen --environment dev --deny-fail-closed)
cmp target/dual-package/build/main.elf target/artifacts/logic.elf
for run in first repeat; do
  dir="$driver/pc-relative"
  if [[ "$run" = repeat ]]; then dir="$dir/repeat"; fi
  cp "$dir/signed-dual-data2.json" docs/
  cargo run --locked --manifest-path "$driver/Cargo.toml" -- dual-data2
  node "$lab/binding.mjs" dual
  cmp "$lab/$run.json" target/logic-review-dual-data2/evidence.json
done
