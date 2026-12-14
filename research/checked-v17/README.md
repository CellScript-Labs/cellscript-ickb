# Signed local replay on CellScript 0.40

The [application snapshot](https://github.com/CellScript-Labs/cellscript-ickb/tree/e992113b6d6c00d066a458a60093f9b1205da9ad) was built with [CellScript 79fe860d2](https://github.com/CellScript-Labs/CellScript/commit/79fe860d2e20c35b7e73a71800fe5347e59f8f39). Compiled and independent admission reproduced the same guest bytes, effects, ordered proof records and runtime access inventories for the [selected entries](entries.json).

| Scope | Per admission mode |
|---|---:|
| Entries | 3 |
| Proof records | 182 |
| Generated TypeScript SDK tests passed | 23 |
| Conditional skips | 13 |

The [deployment manifest](programs.sha256) pins both translated and reference programs. These entries match the translated binaries by SHA-256. Multiple entries can compile to the same bytes.

- `src/logic.cell` with `action verify`

The node harness ran on a fresh private integration chain. The archived receipts are [signed-logic.json](receipts/signed-logic.json). The driver reran the receipt assertions against these program identities. SDK tests above check generated builders. They do not establish wallet approval for every transaction. Only the programs exercised by the receipts have node evidence here. No production equivalence or deployment approval is claimed.

## Replay

Use a full clone with the project reference dependencies, Node 22 and TypeScript 5.9.3 on PATH. Prepare the original reference binaries according to the repository instructions. The [host harness](source.rev) uses its own [Rust dependency pin](host.rev) for the node utilities. Keep that commit available in `.deps/cellscript`. Set `CELLC` to the absolute path of the native binary built at [compiler.rev](compiler.rev).

Check out the original reference programs in `tests/benchmarks` at `9120a799eec0636f863fc11617a6e5f37bae1505`.

Run `./research/checked-v17/replay.sh` from the repository root. For a new local deployment set `CKB_BIN` to the integration binary from [node/ckb.rev](../../node/ckb.rev) and add `--fresh`. Fresh deployment identities can differ. The driver checks the binary hash, reference identities and application checks on the new chain.
