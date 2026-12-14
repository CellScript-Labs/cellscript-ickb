#!/usr/bin/env bash
# Compare the pre-split release and closure matrices, the archived default
# branch and the later evidence pin. Never check out or modify a compiler.
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/prepare.sh
mkdir -p target
out=$(mktemp -d "$PWD/target/history.XXXXXXXX")
printf 'Temporary evidence directory %s\n' "$out"
old=91ac6e73d23022ebfdeb61bf8fc4296d6199abc1
closure=36c4c3664f9c15cb132de8bac9301c0cb8c5e99e
main=0e18ccd97bd75cac7de9211dc8d344c0bc08942f
review=9120a799eec0636f863fc11617a6e5f37bae1505
parent="$out/parent.git"
archive="$out/archive.git"
git init --bare -q "$parent"
git -C "$parent" fetch -q --no-tags --depth=1 https://github.com/CellScript-Labs/CellScript.git "$old" "$closure"
git -C "$parent" show "$old:tests/benchmarks/ickb_diff/matrix.json" >"$out/release.json"
git -C "$parent" show "$closure:tests/benchmarks/ickb_diff/matrix.json" >"$out/closure.json"
git init --bare -q "$archive"
git -C "$archive" fetch -q --no-tags https://github.com/CellScript-Labs/cellscript-ickb-equivalence.git "$main" "$review"
git -C "$archive" merge-base --is-ancestor "$main" "$review"
test "$(git -C "$archive" rev-list --count "$main..$review")" = 12
git -C "$archive" diff --name-only "$main" "$review" >"$out/changed.txt"
diff -u - "$out/changed.txt" <<'END'
README.md
ickb_diff/matrix.json
ickb_specs/README.md
ickb_specs/ickb_logic.cell
ickb_specs/limit_order.cell
ickb_specs/owned_owner.cell
END
git -C "$archive" show "$main:ickb_diff/matrix.json" >"$out/default.json"
test "$(git -C tests/benchmarks rev-parse HEAD)" = "$review"
for model in ickb_logic limit_order owned_owner; do
  git -C "$archive" show "$review:ickb_specs/$model.cell" | cmp "tests/benchmarks/ickb_specs/$model.cell" -
done
sha256sum -c - <<END
66518cad2bd6c57005e44bf21282ae09d4a9739d3c7b64615598eac11191c8f8  $out/release.json
0474820c8445a24db9ead8ed5f2b50cc24d7c090c1833624e13ad8f4d12e7604  $out/closure.json
6395966e776b3779ac7b3d3f9e64afa63ab603da5e10da6c9f202e011dcc22c7  $out/default.json
6cecc82e4ccaa9de955c60be9243cbd696ecf60551209d81df1ce2668f8bb409  tests/benchmarks/ickb_diff/matrix.json
034bc6b427522245c9fdbbe900ee1cd40ad23bb77e8eee88c9c1cfc6abbef305  tests/benchmarks/ickb_diff/claim_manifest.json
END
jq -e '(.families | length) == 8 and ([.families[].branches | length] | add) == 14' tests/benchmarks/ickb_diff/claim_manifest.json

# Select the dedicated test twice. Each trial rechecks the full transaction
# against its original evidence before the group rows are compared.
for trial in first second; do
  cargo test --locked --test ickb_diff group_history::public_groups_match_the_frozen_case_inventory \
    -- --exact --test-threads=1 | tee "$out/$trial.log"
  grep -Fq 'test result: ok. 1 passed; 0 failed;' "$out/$trial.log"
  cp target/public-groups.tsv "$out/$trial.tsv"
done
cmp "$out/first.tsv" "$out/second.tsv"
cmp docs/public-groups.tsv "$out/second.tsv"
jq -enS --slurpfile release "$out/release.json" --slurpfile closure "$out/closure.json" \
  --slurpfile default "$out/default.json" --slurpfile latest tests/benchmarks/ickb_diff/matrix.json \
  --rawfile history docs/ickb-groups.tsv --rawfile public "$out/second.tsv" \
  -f scripts/history.jq >"$out/history.json"
diff -u <(jq -S . docs/history.json) "$out/history.json"
cp "$out/history.json" target/history.json
