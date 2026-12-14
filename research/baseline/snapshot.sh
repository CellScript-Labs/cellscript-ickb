# SPDX-License-Identifier: MIT
# Run the pre-migration experiments with their original source, SDK drivers,
# node assertions, receipts and dependency pins. CI checks out only the tip.
stage_historical_logic() {
    local pin repo work
    pin=$(cat research/baseline/project.rev)
    [[ "$pin" =~ ^[a-f0-9]{40}$ ]]
    repo="$PWD"
    mkdir -p target
    work=$(mktemp -d "$PWD/target/baseline.XXXXXXXX")
    if ! git cat-file -e "$pin^{commit}" 2>/dev/null; then
        repo="$work/history.git"
        git init --quiet --bare "$repo"
        git -C "$repo" fetch --quiet --no-tags --depth 1 https://github.com/CellScript-Labs/cellscript-ickb.git "$pin"
    fi
    git -C "$repo" archive "$pin" | tar -xf - -C "$work"
    cmp research/baseline/compiler.rev "$work/compiler.rev"
    cd "$work"
}
