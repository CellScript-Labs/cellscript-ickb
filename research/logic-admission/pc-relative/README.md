# Logic after the PC-relative checker correction

The [unchanged source](../../../src/logic.cell) passed independent admission at
[compiler b36b56f88](https://github.com/CellScript-Labs/CellScript/commit/b36b56f88e635459ab1d92f69b0951c569ba6dce).
The [earlier trial](../dual/) remains pinned. The new 31,528-byte ELF has a
different SHA-256 and Script identity. A deployment must rebind the token
arguments and obtain new signatures.

## Reproduction

From the repository root with Rust 1.97.1 and Node 22.18 or later, run

```sh
research/logic-admission/pc-relative/replay.sh --saved
CKB_BIN=/absolute/path/to/ckb research/logic-admission/pc-relative/replay.sh --fresh
```

The saved run needs no running node. Both commands extract the exact
[compiler](compiler.rev) and [SDK](../sdk.rev), compile the [named package](../dual/Cell.toml)
with a frozen lock and enforce the candidate ELF digest. The staged node
runner changes only the expected Logic digest. Its historical measurement
helpers stay pinned by the [repository compiler](../../../compiler.rev).
Set `CELLSCRIPT_REPO` to reuse a local Git object store. All outputs stay
under the trial's own directory in `target/`.

The fresh run creates two pairs of disposable chains with independently
generated keys on [CKB 0.207.0](../../../node/ckb.rev). Each pair runs the
pinned Rust Logic and the candidate against the same starting conditions.
The [first](signed-dual-data2.json) and [second](repeat/signed-dual-data2.json)
pairs include deployment, deposit, mint, transfer and a DAO withdrawal request.
Each chain commits all five transactions and rejects twelve controls. Each
mint issues 97,390,488,752 units. Redemption at maturity is outside this trial.

The [admission report](evidence.json) covers the first pair. Developer and
Architect reconstruct the same Logic groups and signed bytes. The transfer
has only external scripts and both modes decline native admission. All 54
ProofPlan records pass strict checking. The [shared verifier](../dual/check.mjs)
checks both generated SDKs, witness placement and repeated group results.

## Measured Logic groups

The [first](groups.jsonl) and [second](repeat/groups.jsonl) VM replays agree
on all six group measurements. Cycle counts exclude the wallet, DAO and xUDT
groups. Touched page bytes measure the guest page footprint.

| Step | Role | Rust cycles | CellScript cycles | [Earlier CellScript](../dual/groups.jsonl) cycles |
| --- | --- | ---: | ---: | ---: |
| Deposit | Type | 85,441 | 51,367 | 51,379 |
| Mint | Type | 75,839 | 54,226 | 54,226 |
| Withdrawal request | Lock | 87,080 | 61,423 | 61,423 |

| Program | ELF bytes | Deployment CKB | Stack bytes | Touched page bytes |
| --- | ---: | ---: | ---: | ---: |
| Rust | 54,656 | 54,756 | 2,784 | 602,112 |
| CellScript | 31,528 | 31,628 | 7,328 | 45,056 |

The candidate uses 4,544 more stack bytes than Rust. The 12-cycle change on
deposit compares two compiler revisions and distinct deployments. The
[checker correction](../../../CELLSCRIPT_FEEDBACK.md#pc-relative-literal-hash-read--2026-12-13)
affects offline verification. This study leaves the historical execution
matrix and its cost assertions intact.
