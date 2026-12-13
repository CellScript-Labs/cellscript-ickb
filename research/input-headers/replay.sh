#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?pass the compiler clone containing compiler.rev}")
: "${CELLC:?set CELLC to the absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
case "${2:---saved}" in
    --saved) fresh=0 ;;
    --fresh) fresh=1; CKB_BIN=$(realpath "${CKB_BIN:?set CKB_BIN to the pinned local CKB}"); export CKB_BIN ;;
    *) exit 2 ;;
esac
cd "$repo"
./scripts/prepare.sh --node
(cd "$lab" && sha256sum --check receipts.sha256)
mkdir -p target
work=$(mktemp -d "$repo/target/input-headers.XXXXXXXX")
trap 'rm -r -- "$work"' EXIT
out=$work/results
if ((fresh)); then
    out=$(mktemp -d "$repo/target/header-receipts.XXXXXXXX")
    echo "New local receipts in $out"
fi
mkdir -p "$out"
host="$work/cargo"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export SDK_CLI="$CELLC"
pin=$(cat "$lab/compiler.rev")
git -C "$compiler" cat-file -e "$pin^{commit}"
for variant in control node; do
    stage="$work/$variant"
    mkdir "$stage"
    git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -xf - -C "$stage"
    cd "$stage"
    ln -s "$repo/.deps" .deps
    ln -s "$repo/tests/benchmarks" tests/benchmarks
    patch --fuzz=0 -p1 <"$lab/$variant.patch"
    cp "$lab/groups.rs" node/src/header_groups.rs
    driver=research/logic-admission
    pkg=target/dual-package
    mkdir -p "$pkg/src"
    cp "$driver/dual/Cell.toml" "$pkg/"
    if [[ $variant == control ]]; then
        cp research/authoring-v16/source/src/logic.cell src/
        cp research/dual-sdk/dual.lock "$pkg/Cell.lock"
    else
        cp "$lab/logic.cell" src/
        cp "$lab/dual.lock" "$pkg/Cell.lock"
        cp "$lab/dual.lock" "$driver/dual/Cell.lock"
        cp "$lab/plain.lock" "$driver/package/Cell.lock"
        for file in compiler.rev "$driver/compiler.rev" "$driver/dual/compiler.rev"; do cp "$lab/compiler.rev" "$file"; done
        "$driver/prepare.sh" "$compiler" "$repo/.deps/ckb-sdk-rust"
        cp "$lab/entries.json" research/authoring-v16/entries.json
    fi
    cp src/logic.cell "$pkg/src/main.cell"
    (cd "$pkg" && "$CELLC" build --artifact logic --artifact-assurance independent --frozen --environment dev --deny-fail-closed)
    "$CELLC" verify-artifact "$pkg/build/main.elf" --verify-sources --artifact-assurance independent
    sha256sum --check "$lab/$variant.sha256"
    # The two proof drivers have the same Cargo package name at different paths.
    export CARGO_TARGET_DIR="$host/$variant"
    for trial in first repeat; do
        dir="$out/$trial"
        mkdir -p "$dir"
        file=signed-dual-data2.json
        if [[ $variant == control ]]; then
            archive="$driver/pc-relative"
            if [[ $trial == repeat ]]; then archive="$archive/repeat"; fi
            cp "$archive/$file" "docs/$file"
        elif ((fresh)); then
            export RUN_DIR="$work/chain-$trial"
            mkdir "$RUN_DIR"
            cargo run --locked --manifest-path node/Cargo.toml -- --logic-dual-data2
            cp "$RUN_DIR/$file" "docs/$file"
        else
            cp "$lab/$trial/$file" "docs/$file"
        fi
        export LOGIC_RECEIPT="$stage/docs/$file"
        log="$work/$variant-$trial.log"
        cargo test --locked --manifest-path node/Cargo.toml logic::verification::fresh \
            -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$log"
        grep -Fq 'test result: ok. 1 passed;' "$log"
        sed -nE 's/^.*(LOGIC|REFUSAL)_GROUP //p' "$log" >"$dir/$variant.jsonl"
        if [[ $variant == node ]]; then
            cp "docs/$file" "$dir/"
            CARGO_TARGET_DIR="$host/sdk" cargo run --locked --manifest-path "$driver/Cargo.toml" -- dual-data2
            node research/dual-sdk/binding.mjs dual
            cp target/logic-review-dual-data2/evidence.json "$dir/"
        fi
        node "$lab/check.mjs" "$dir" "$variant" "$fresh"
        if [[ $variant == control || $fresh == 0 ]]; then cmp "$dir/$variant.jsonl" "$lab/$trial/$variant.jsonl"; fi
        if [[ $variant == node && $fresh == 0 ]]; then cmp "$dir/evidence.json" "$lab/$trial/evidence.json"; fi
    done
done
node "$lab/check.mjs" "$out" pair "$fresh"
