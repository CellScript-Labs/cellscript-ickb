#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
compiler=${1:?Pass the absolute path to an independent compiler checkout containing commit 3ebcd53b}
revision=3ebcd53b3ccdc004ea1a9878631c065d0890edfc
git -C "$compiler" cat-file -e "$revision^{commit}"
./scripts/prepare.sh
mkdir -p target
dir=$(mktemp -d "$PWD/target/assurance.XXXXXXXX")
printf 'Isolated review directory %s\n' "$dir"
mkdir -p "$dir/tests/benchmarks" "$dir/.deps/"{cellscript,ckb-sdk-rust,nervina} "$dir/composition"
git -C "$compiler" archive "$revision" | tar -xf - -C "$dir/.deps/cellscript"
for path in .deps/ckb-sdk-rust .deps/nervina tests/benchmarks; do
  git -C "$path" archive HEAD | tar -xf - -C "$dir/$path"
done
cp Cargo.toml composition/review/{Cargo.lock,recipe.json,modes.json} "$dir"
cp -R src "$dir"
cp -R composition/{limit,order} "$dir/composition"
cp tests/settlement.rs composition/review/review.rs "$dir/tests"
mkdir "$dir/docs"
cp docs/{settlement,replacements}.json "$dir/docs"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/assurance-build}"
cd "$dir"
cargo test --locked --test review review_modes -- --exact --nocapture | tee review.log
grep -Fq 'test result: ok. 1 passed;' review.log
