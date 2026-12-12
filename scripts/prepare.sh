#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

checkout() {
  local path=$1 repository=$2 revision=$3
  if [[ ! -e "$path" ]]; then
    local temp
    temp=$(mktemp -d "$path.XXXXXXXX")
    git -C "$temp" init -q
    git -C "$temp" fetch -q --no-tags --depth 1 "$repository" "$revision"
    git -C "$temp" checkout -q --detach FETCH_HEAD
    mv -T "$temp" "$path"
  fi
  [[ "$(git -C "$path" rev-parse HEAD)" == "$revision" && -z "$(git -C "$path" status --porcelain)" ]] ||
    { echo "Unexpected revision or local changes in $path" >&2; exit 1; }
}
mkdir -p .deps
checkout .deps/cellscript https://github.com/CellScript-Labs/CellScript.git "$(cat compiler.rev)"
checkout tests/benchmarks https://github.com/CellScript-Labs/cellscript-ickb-equivalence.git 9120a799eec0636f863fc11617a6e5f37bae1505
checkout .deps/nervina https://github.com/CellScript-Labs/cellscript-nervina-dex.git 749ec034de136d75aa6e2eddb1cca2edf24408ca
checkout .deps/ckb-sdk-rust https://github.com/nervosnetwork/ckb-sdk-rust.git 1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce
if [[ ${1:-} == --node ]]; then
  checkout .deps/ckb https://github.com/nervosnetwork/ckb.git "$(cat node/ckb.rev)"
fi
