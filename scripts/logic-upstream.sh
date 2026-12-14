#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Reproduce the three upstream test runs and verify the recorded differences.
set -euo pipefail
cd "$(dirname "$0")/.."
unset CARGO_TARGET_DIR ICKB_FUZZ_CASES ICKB_FUZZ_CASE_SEED ICKB_FUZZ_SEED
./scripts/prepare.sh
ref=.deps/ickb
pin=$(cat upstream.rev)
original=f7bbf7fe691d449a68a4b973d3102b7af28b2c9b
if [[ ! -e "$ref" ]]; then
  git clone --quiet --no-checkout https://github.com/ickb/contracts.git "$ref"
  git -C "$ref" checkout -q --detach "$pin"
fi
test "$(git -C "$ref" rev-parse HEAD)" = "$pin"
test -z "$(git -C "$ref" status --porcelain)"
git -C "$ref" diff --exit-code "$original" "$pin" -- scripts/build scripts/contracts scripts/deployment schemas
for name in ickb_logic owned_owner limit_order xudt; do
  cmp "$ref/scripts/build/release/$name" "tests/benchmarks/ickb_diff/original_binaries/$name"
done

mkdir -p target
out=$(mktemp -d "$PWD/target/logic.XXXXXXXX")
printf 'Logic evidence directory %s\n' "$out"
cargo run --locked --example logic -- "$out"
for variant in default no-inline; do
  snapshots=docs
  if [[ "$variant" == default ]]; then
    unset ICKB_LOGIC_NO_INLINE_ELF
    cargo run --locked
    cmp "$out/default/build/debug/ickb_logic" target/artifacts/logic.elf
  else
    snapshots=docs/logic-no-inline
    export ICKB_LOGIC_NO_INLINE_ELF="$out/no-inline/build/debug/ickb_logic"
  fi
  jq -es 'add | length == 149 and (unique_by(.fixture_sha256) | length) == 149' "$snapshots"/logic{,-edges,-dao}.json
  cargo test --locked --test logic -- --test-threads=1 | tee "$out/$variant/pairs.log"
  grep -Fq 'test result: ok. 3 passed;' "$out/$variant/pairs.log"
done
unset ICKB_LOGIC_NO_INLINE_ELF
(
  cd "$ref/scripts/tests"
  RUSTUP_TOOLCHAIN=1.95.0 cargo test --locked --lib --no-run --message-format=json
) >"$out/tests.jsonl"
bin=$(jq -r 'select(.reason=="compiler-artifact" and .target.name=="tests" and .executable!=null)|.executable' "$out/tests.jsonl")
test -x "$bin"

for variant in reference default no-inline; do
  log="$out/$variant/run.log"
  status=0
  (cd "$out/$variant" && CAPSULE_TEST_ENV=debug "$bin" --test-threads=1) >"$log" 2>&1 || status=$?
  printf '%s\n' "$status" >"$out/$variant/exit"
  printf '%s process exit %s\n' "$variant" "$status"
  grep '^test result:' "$log" || { tail -n 30 "$log" >&2; exit 1; }
  grep '^test tests::' "$log" >"$out/$variant/tests.txt"
  digest=$(sha256sum "$out/$variant/tests.txt" | cut -d' ' -f1)
  jq -Re -s --arg digest "$digest" --argjson exit "$status" \
    --arg code "$(jq -r --arg v "$variant" '.variants[$v].deployment.ckb_data_hash' "$out/build.json")" \
    --arg original "$(jq -r '.variants.reference.deployment.ckb_data_hash' "$out/build.json")" \
    -f scripts/logic-upstream.jq "$log" >"$out/$variant/result.json"
done
jq -S --slurpfile ref "$out/reference/result.json" --slurpfile default "$out/default/result.json" \
  --slurpfile no_inline "$out/no-inline/result.json" \
  '.variants.reference.suite=$ref[0] | .variants.default.suite=$default[0] | .variants["no-inline"].suite=$no_inline[0]' \
  "$out/build.json" >"$out/report.json"
diff -u docs/logic-upstream.json "$out/report.json"
printf 'Reproduced the recorded differences. Only the release identity assertion differs for each replacement.\n'
