# Signed Logic transactions and ProtocolBundle admission

**Historical control.** The [explicit dual-role trial](dual/) uses a new compiler pin and separately signed deployment. It preserves this record of the earlier refusals and extends both assurance modes through the withdrawal request.

Both Developer and Architect reproduce the **640-byte deposit and 562-byte conversion** from the [Data2 run](../../docs/signed-withdrawal-data2.json). Both decline the Logic Lock spend, each Data1 receipt Type, and each transfer containing only external scripts. Every transaction in the table committed locally. Bundle admission is an additional check with its own scope.

| Signed transaction | Logic group | Data1 admissions | Data2 admissions |
| --- | --- | --- | --- |
| Deposit, 640 bytes | Type output 1 | Outside target profile | Both match, code dependency 2 |
| Convert receipt, 562 bytes | Type input 0 | Outside target profile | Both match, code dependency 1 |
| Transfer token, 493 bytes | None | No native artifact | No native artifact |
| Prepare DAO withdrawal, 716 bytes | Lock input 0 | Entry role mismatch | Entry role mismatch |

The [first Data1 ledger](logic.json) covers three wallet transactions. The [second Data1 ledger](withdrawal.json) and [Data2 ledger](withdrawal-data2.json) include the fourth. Each ledger covers the CellScript arm only. The deployment transaction supplies two code Cells and wallet funding. It has no active Logic group. See [node execution and signed controls](../../docs/SIGNED_LOGIC.md) for the original arms and independent VM checks.

## Reproduce

Use Linux, Rust 1.97.1 and Node.js with native TypeScript stripping, tested on 26.13.1. Supply a local checkout containing [the compiler revision](compiler.rev). That development commit may be unavailable in a public clone. The optional replay runs outside the public compiler CI claim.

```bash
./scripts/prepare.sh
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 cargo run --locked
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 research/logic-admission/replay.sh /path/to/CellScript
```

The [preparation script](prepare.sh) extracts the compiler and [SDK](sdk.rev) commits with Git archive. Pass an SDK checkout as a second argument to replace the default `.deps/ckb-sdk-rust` location. The [runner](replay.sh) uses its own lockfile and target. It checks all three records and [the metadata comparison](proof.json). Inputs, generated SDKs, ELFs and sidecars remain under `target/logic-review-*` for inspection.

## What is bound

[The harness](src/main.rs) stages the existing [Logic source](../../src/logic.cell) under the fixed [manifest](package/Cell.toml) and [lockfile](package/Cell.lock). It checks the genesis and chain, compares both compiled ELFs byte for byte with the public build and restores both archived code binaries before recomputing the deployment hash. The xUDT script uses the actual Logic script hash and owner flags. The runner resolves the named input ports to prior outputs and binds capacities, scripts, Cell commitments, dependencies, and the deposit header. The two receipts point at different physical positions. The deposit's output 0 Lock is dormant until spent.

Developer rebuilds the locked source module. Architect verifies its ELF, metadata, lowering record and source map with the independent checker. For admitted transactions, each mode checks the Recipe projection and reconstructs the entire signed transaction. The checks compare bytes, group membership, network, zero fee and raw transaction hash. They reject a changed signature under the old commitment, swapped dependencies (PB203), a missing claimed mint header (PB211), the wrong Recipe entry position and mixed assurance identities. Full native bundle hashes remain local to each run.

[The SDK check](check.mjs) confirms that `verify` has no parameters and encodes no entry bytes. A 65-byte secp256k1 signature occupies the Lock field of each 85-byte WitnessArgs. Withdrawal keeps the original empty slot before the holder's signed slot. Its attempted descriptor explicitly preserves that whole-slot placeholder. Neither admission reaches materialization for that transaction. This replay does not sign, run the VM, or infer the external authorization rules.

## Compatibility boundaries

* **Deployment.** Compiler `c4a998a8` and public `1f465296` emit the same 31,600 bytes. The CKB profile requires VM 2 and Data2. The [pinned node](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L900-L930) selects VM 1 for Data1 and VM 2 for Data2 when active. Their [syscall sets](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/syscalls/generator.rs#L34-L57) differ. A successful Data1 transaction provides execution evidence for its path. It cannot certify all emitted code for VM 1. Changing hash type changes both Logic identity and the xUDT owner, so the Data2 experiment used its own deployments and signatures.
* **Entry role.** Receipt creation and conversion select `action verify` in a Type group. The same ELF executes as a Lock during withdrawal. Developer requires the matching entry kind and Architect reports that the Lock role is incompatible with this Action. The SDK exposes no Lock entry. The replay keeps that refusal. A checked dual-role implementation requires a shared deployment identity and explicit group semantics.
* **External participants.** An isolated transfer invokes only the original secp256k1 Lock and xUDT Type. ProtocolBundle requires at least one native artifact. The transfer remains visible as the previous output consumed at withdrawal.
* **Evidence.** The two compilers infer the same 14 context reads. Schema 79 reports 50 covered records, including four source selectors. Schema 80 reports 54 and distinguishes loop and conditional indexes in eight selectors. Removing origin, scope, reads and coverage for the same projection used in the [upstream comparison](../../examples/logic.rs) yields 29 and 35 distinct records. The projected counts describe evidence precision. They do not establish conservation or protocol equivalence.

The runner adapts the [Co-Build mixed-entry study](https://github.com/CellScript-Labs/cellscript-cobuild/tree/5e7239b11d8f7df79af1c0de17eea06cb61c1942/research/mixed-bundle) and [iCKB settlement study](../witness-transport/) under the [MIT license](../../LICENSE). Original contributions and dependencies retain [their notices](../../NOTICE.md).
