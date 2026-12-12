#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/witness-transport"
compiler=$(realpath "${1:?supply the CellScript checkout recorded in compiler.rev}")
proofs=$(realpath "${2:?supply the pinned rgbpp/tests/fixtures/spv-proofs.json}")
(cd "$lab" && sha256sum --check SHA256SUMS)
test "$(git -C "$compiler" rev-parse HEAD)" = "$(cat "$lab/compiler.rev")"
test -z "$(git -C "$compiler" status --porcelain)"
mkdir -p target
log=$(mktemp "$root/target/witness-transport.XXXXXXXX")
# Use the archived signed settlement, including its actual deployment hashes.
research/failure-abi/replay.sh "$compiler" --candidate | tee "$log"
trial=$(sed -n 's/^Trial //p' "$log")
test "$(dirname "$trial")" = "$root/target"
[[ "$trial" == "$root"/target/failure-abi.???????? ]]
cd "$trial"
export CARGO_TARGET_DIR="$trial/target"
cp composition/review/review.rs tests/
cp "$lab"/{recipe,modes}.json .
cp "$lab/vectors.rs" tests/
node "$lab/restore.mjs" "$proofs" vectors.json
cargo test --locked --test review review_modes -- --exact --test-threads=1
cargo test --locked --test review review_committed_settlement -- --exact --test-threads=1
for f in modes recipe; do
    cmp "target/receipt-replay/$f.json" "$lab/signed-$f.json"
done
export CARRIER="$trial/target/settlement"
cargo test --locked --test vectors preserve_frozen_vectors -- --exact --test-threads=1
cmp target/transport.json "$lab/transport.json"
echo "Verified settlement and frozen witness vectors in $trial"
