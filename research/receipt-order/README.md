# First transaction failure and individual Type exits

The [0.36 compiler](https://github.com/CellScript-Labs/CellScript/commit/80707f96fd1f37872f2dba81839d91ddf4a27bab) and [0.40 development compiler](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) agree on all 187 historical decisions. Two transactions report different exits. In both, a receipt Type and an xUDT Type reject the same mint. A new script hash changes which failure the transaction reports first.

The pinned verifier stores [Type groups in hash order](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L940-L942) and [stops on a failing group](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/verify.rs#L201). The [measurement record](report.json) gives each group hash, input or output indices, execution cycles and exit. The transaction-level check remains separate from each group measurement.

| Wrong owner | First exit, 0.36 → 0.40 | Receipt exit | Receipt cycles | xUDT exit | xUDT cycles |
| --- | --- | ---: | ---: | ---: | ---: |
| One receipt | 48 → −52 | 48 | 6,601 → 6,573 | −52 | 16,337 |
| Two receipts | −52 → 48 | 48 | 8,652 → 8,624 | −52 | 18,097 |

The original iCKB side reports 11 for both. Separate group stability across compiler versions does not establish numeric parity with the original iCKB program. Changing placement or wrapping a failed group to recover a preferred number would change the experiment.

## Reproduce

Run `./research/receipt-order/replay.sh` from the repository root using Rust 1.97.1 and Node 22.18.0. The script exports pinned Git trees under a fresh target directory. It installs the same [test-only group assertions](https://github.com/CellScript-Labs/CellScript/commit/b0b241c5de2a4c0d29aafe7256dd378457054339) in both copies after comparing the original fixture runners. The compiler and dependency source trees stay at their respective revisions.

The old runner checks the [reviewed 0.36 benchmark](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505) with 222 tests and one ignored exporter. The newer runner invokes the explicit candidate exporter for all 187 measured cases. The comparison pins a digest over the complete exported JSON after removing only the two dynamic transaction context hashes per execution. The exporter inherits the historical source field from its input. The script pins the executing compiler separately.

## What changed

* All 37 accepts and 150 refusals hold. Fees, occupied capacity, transaction sizes, original binary identities and original numeric exits agree across builds.
* The CellScript artifact digest changes in 173 rows. Four Owned-Owner fixtures update related Type hashes. Auxiliary code and patched reference identities also change. The report counts each field separately.
* Ten accepted receipt cases each save 36 cycles. Accepted transaction cycles sum to 788,826 and 788,466. Rejected rows use zero as the historical unmeasured transaction value. The group measurements above come from separate VM executions.
* The newer candidate keeps `NOT_PROVEN` and `production_equivalence_claim = false`. This study leaves the historical submodule and its claim manifest intact. The compiler backend gate still checks its pinned matrix. The native Logic deployment and the mapped order study have their own acceptance records.

## Backend failure reconciliation

The full backend gate on `b52e7e278` stopped at `ickb_diff` with 49 passes, 173 failures and one ignored maintenance test. All 173 scenario names and both executable SHA-256 values per failure match the changed executable set in this comparison. The other differences above remain observable.

To check the same failure set, capture both streams of `./scripts/cellscript_gate.sh backend` in the pinned compiler checkout. Supply the absolute log path to this study with `ICKB_BACKEND_LOG=/absolute/path/to/backend.log ./research/receipt-order/replay.sh`. This optional check expects the failed 0.40 run and its Rust assertion format. It diagnoses that run without modifying either matrix or approving a new baseline.
