#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Re-run the untouched tests at the original pin with the three staged binaries.
set -euo pipefail
cd "$(dirname "$0")/.."
unset CARGO_TARGET_DIR
out=$(realpath "${1:?Pass the evidence directory printed by scripts/logic-upstream.sh}")
cmp docs/logic-upstream.json "$out/report.json"
ref=f7bbf7fe691d449a68a4b973d3102b7af28b2c9b
work=$(mktemp -d "$PWD/target/logic-legacy.XXXXXXXX")
printf 'Original suite evidence directory %s\n' "$work"
git -C .deps/ickb archive "$ref" scripts | tar -x -C "$work"
cmp "$work/scripts/build/release/ickb_logic" "$out/reference/build/debug/ickb_logic"
(
  cd "$work/scripts/tests"
  RUSTUP_TOOLCHAIN=1.74.0 cargo test --locked --lib --no-run --message-format=json
) >"$work/tests.jsonl"
bin=$(jq -r 'select(.reason=="compiler-artifact" and .target.name=="tests" and .executable!=null)|.executable' "$work/tests.jsonl")
test -x "$bin"
for variant in reference default no-inline; do
  digest=$(jq -r --arg v "$variant" '.variants[$v].deployment.elf_sha256' "$out/report.json")
  test "$digest" = "$(sha256sum "$out/$variant/build/debug/ickb_logic" | cut -d' ' -f1)"
  log="$work/$variant.log"
  status=0
  (cd "$out/$variant" && CAPSULE_TEST_ENV=debug "$bin" --test-threads=1) >"$log" 2>&1 || status=$?
  printf '%s process exit %s\n' "$variant" "$status"
  test "$status" = 101
  grep -Fqx 'test tests::test_empty_args ... FAILED' "$log"
  grep -Fqx 'test tests::test_success ... FAILED' "$log"
  grep -F 'test result: FAILED. 0 passed; 2 failed; 0 ignored;' "$log"
  grep -Eq '^error_string: .*Inputs\[0\]\.Lock, cause: ValidationFailure: see error code 6 .*#6 .*expected_error_code: 5$' "$log"
  grep -Eq '^pass verification: .*Inputs\[0\]\.Lock, cause: ValidationFailure: see error code 5 .*#5 ' "$log"
done
printf 'Reproduced both legacy assertion failures on every ELF. Input Lock exits are 6 and 5.\n'
