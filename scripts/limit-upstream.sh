#!/usr/bin/env bash
# Use the same host tests twice and replace only the guest limit_order binary.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
ref="$root/.deps/ickb/scripts"
test "$(git -C "$ref" rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C "$ref" status --porcelain)"
for name in ickb_logic owned_owner limit_order xudt; do
  cmp "$ref/build/release/$name" "tests/benchmarks/ickb_diff/original_binaries/$name"
done
cargo run --locked
tmp=$(mktemp -d "$root/target/limit.XXXXXXXX")
printf 'Upstream test reports in %s\n' "$tmp"
(
  cd "$ref/tests"
  unset CARGO_TARGET_DIR
  RUSTUP_TOOLCHAIN=1.95.0 cargo test --locked --lib --no-run --message-format=json >"$tmp/build.log"
)
bin=$(jq -r 'select(.reason=="compiler-artifact" and .target.name=="tests" and .executable!=null)|.executable' "$tmp/build.log")
test -x "$bin"
for arm in release cellscript; do
  dir="$tmp/$arm"
  mkdir -p "$dir/build/debug"
  cp "$ref"/build/release/{ickb_logic,xudt,limit_order,owned_owner} "$dir/build/debug/"
  if [[ "$arm" == cellscript ]]; then
    cp target/artifacts/match_order.elf "$dir/build/debug/limit_order"
  fi
  (cd "$dir" && CAPSULE_TEST_ENV=debug "$bin" tests::limit_order:: --test-threads=1) | tee "$dir/report.log"
  grep -Fq 'test result: ok. 58 passed; 0 failed; 0 ignored;' "$dir/report.log"
  awk '$1=="test" && $2 ~ /^tests::limit_order::/ && $NF=="ok"{ print $2 }' "$dir/report.log" | LC_ALL=C sort -u >"$dir/names"
  test "$(wc -l <"$dir/names")" -eq 58
done
cmp "$tmp/release/names" "$tmp/cellscript/names"
{
  printf 'test\trelease\tcellscript_limit_order\n'
  awk '{print $1 "\tok\tok"}' "$tmp/release/names"
} | cmp - docs/limit-upstream.tsv
