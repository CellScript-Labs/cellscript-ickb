#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/prepare.sh
root=$PWD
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
for hash in "$original" 454cfa966052a621c4e8b67001718c29ee8191a2 31d593f163fc03ad2936976ccd9cafa514cc7252 "$pin"; do
  for bin in ickb_logic limit_order owned_owner xudt; do
    git -C "$ref" show "$hash:scripts/build/release/$bin" | cmp - "tests/benchmarks/ickb_diff/original_binaries/$bin"
  done
done
mkdir -p target
out="$root/target/protocol_vectors.json"
(cd "$ref/scripts/vector-gen" && RUSTUP_TOOLCHAIN=1.95.0 cargo run --locked --release -- "$out")
echo "efe11c60a329ad41526c47238099d53deec39d813b749cf024b4003b5a84bfe0  $out" | sha256sum --check
jq -r '.depositToIckb[]|[.arDecimal,.unoccupiedShannons,.expectedIckb]|@tsv' "$out" | cmp - tests/ickb_diff/deposit_vectors.tsv
jq -r '
.limitOrderMatch[]
| select(.verdict != "InvalidMatch")
| select((.input.ckb|tonumber) - (.input.ckbUnoccupied|tonumber) ==
         (.output.ckb|tonumber) - (.output.ckbUnoccupied|tonumber))
| (if (.input.ckb|tonumber) > (.output.ckb|tonumber) then .ckbToUdt else .udtToCkb end) as $ratio
| [.input.ckb, .input.udt, .output.ckb, .output.udt, $ratio.ckbMul, $ratio.udtMul, .verdict] | @tsv
' "$out" | cmp - tests/ickb_diff/order_value_vectors.tsv
(cd "$ref/scripts/tests" && RUSTUP_TOOLCHAIN=1.95.0 CAPSULE_TEST_ENV=release cargo test --locked)
