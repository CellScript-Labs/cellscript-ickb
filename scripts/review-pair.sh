#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
compiler=${1:?Pass the independent compiler checkout containing commit 3ebcd53b}
revision=3ebcd53b3ccdc004ea1a9878631c065d0890edfc
git -C "$compiler" cat-file -e "$revision^{commit}"
./scripts/prepare.sh
mkdir -p target
dir=$(mktemp -d "$PWD/target/pair-review.XXXXXXXX")
printf 'Pair review directory %s\n' "$dir"
mkdir -p "$dir"/{.deps/cellscript,.deps/ckb-sdk-rust,tests/benchmarks,tests/support,docs}
git -C "$compiler" archive "$revision" | tar -xf - -C "$dir/.deps/cellscript"
git -C .deps/ckb-sdk-rust archive HEAD | tar -xf - -C "$dir/.deps/ckb-sdk-rust"
git -C tests/benchmarks archive HEAD | tar -xf - -C "$dir/tests/benchmarks"
cp Cargo.toml composition/review/Cargo.lock rust-toolchain.toml "$dir"
cp -R src "$dir"
cp tests/pair.rs "$dir/tests/"
cp tests/support/observation.rs "$dir/tests/support/"
cp docs/pair-effects.json composition/review/pair.json "$dir/docs/"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/assurance-build}"
cd "$dir"
cargo run --locked
cargo test --locked --test pair -- --test-threads=1 | tee review.log
grep -Fq 'test result: ok. 1 passed;' review.log
