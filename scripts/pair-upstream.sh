#!/usr/bin/env bash
# Run both suites unchanged. Leave all reference binaries in place.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
unset CARGO_TARGET_DIR
./scripts/upstream.sh
cargo run --locked
ref="$root/.deps/ickb/scripts"
tmp=$(mktemp -d "$root/target/pair.XXXXXXXX")
printf 'Upstream test reports in %s\n' "$tmp"
cd "$ref/tests"
RUSTUP_TOOLCHAIN=1.95.0 cargo test --locked --lib --no-run --message-format=json >"$tmp/build.log"
bin=$(jq -r 'select(.reason=="compiler-artifact" and .target.name=="tests" and .executable!=null)|.executable' "$tmp/build.log")
test -x "$bin"
cd "$tmp"
mkdir -p build/debug
cp "$ref"/build/release/{ickb_logic,xudt,limit_order} build/debug/
cp "$root/target/artifacts/pair.elf" build/debug/owned_owner
export CAPSULE_TEST_ENV=debug
"$bin" tests::owned_owner:: --test-threads=1 | tee owned-owner.log
grep -Fq 'test result: ok. 53 passed; 0 failed;' owned-owner.log

# Preserve the actual exit status and all diagnostics for the broad comparison.
# This run includes the release identity and Rust allocator tests.
"$bin" --test-threads=1 | tee full.log
