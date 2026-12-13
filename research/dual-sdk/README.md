# Logic under both SDK modes

The [first](first.json) and [repeat](repeat.json) Data2 runs rebuild
the [dual-role deployments](../logic-admission/pc-relative/) at
[48f9aa41b](compiler.rev). Both Developer and Architect reconstruct
the 640-byte deposit and 562-byte conversion as Type transactions
and the 716-byte withdrawal request as a Lock spend. The 493-byte
transfer has no native artifact and retains its refusal. The issuer
and xUDT owner stay bound to each deployment.

The [Data1 control](evidence.json) uses the [original v16 signed
transactions](../authoring-v16/signed/). Both modes reject the
two Logic groups outside the target profile and the external-only
transfer. The original node verdicts remain unchanged. The direct
and dual-role builds share a 31,528-byte ELF with distinct checked
entry contracts. This experiment covers Logic only. It leaves the
historical 187-row benchmark and its submodule revision intact.

## Reproduce

Initialize the pinned benchmark checkout as in the signed study.
Use Node 22.18 or newer and the pinned Rust toolchain. Set `CELLC`
to a binary built at [compiler.rev](compiler.rev) using its absolute
path. Pass clones containing that commit and the [pinned CKB
SDK](../logic-admission/sdk.rev).

```sh
research/dual-sdk/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The script extracts [source.rev](source.rev), checks the reference
program digests, loads the source locks and verifies the saved signed
transactions. The [driver](../logic-admission/src/main.rs) checks
the dual-role entry, signature mutation, header and dependency
controls and Recipe projection. Each [builder check](binding.mjs)
compares the entire plan and effects with the Logic manifest and
runs the generated tests on the TypeScript source. The replay checks
all three reports without submitting transactions.
