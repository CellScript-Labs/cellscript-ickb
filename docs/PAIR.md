# Native Owned-Owner replay

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/PAIR.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

The [new entry](../src/pair.cell) uses one executable for the Owner Type and Owned Lock. It removes the witness-supplied model fields from this path. Both groups inspect the actual input and output Scripts. The [historical model](../src/owned_owner.cell), archived scenarios and all stored claims remain unchanged. The [original entry](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/owned_owner/src/entry.rs) and release bytes are identical at [f7bbf7fe](https://github.com/ickb/contracts/tree/f7bbf7fe691d449a68a4b973d3102b7af28b2c9b) and [567e95c9](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46).

## Matching rules

An Owner uses the current Type and an independent spending Lock. Its first four data bytes encode a signed little-endian i32 displacement. Trailing bytes are valid. The target Owned Cell uses the current Lock and the Nervos DAO Type, with exactly eight data bytes encoding a nonzero integer. Using both roles on one Cell is invalid. The [argument rule](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/utils/src/utils.rs) checks the current Script and output Locks with matching code hash and hash type.

On input, a pair shares the full producing transaction hash and uses the previous output indices. On output, a pair uses positions in this transaction. The two sides are independent. The program checks role counts and matches the next Owner to each request in order. When order differs, it counts all claims against each request. Equal counts and exactly one owner per request establish a bijection for distinct input OutPoints and output indices. Worst-case work for differently ordered batches is quadratic. The linear path handles both interleaved and separated batches whose relative orders agree.

The native DAO classifiers check the DAO identity and withdrawal shape. The DAO executable checks its own headers and witnesses. The owner Lock authenticates the spend. The pair program makes no additional ownership or payout assertions.

## Matched VM experiments

Run `./scripts/check.sh` with the public pin in [compiler.rev](../compiler.rev). The [48 transactions](../tests/pair.rs) use Rust 1.97.1, ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. Script validation and independent group tracing each use a 100 million cycle ceiling. The [records](pair.json) include 24 withdrawal requests and 24 claims, with 8 accepts and 16 rejections per phase. All verdicts and exit numbers match. The tests include forward, backward, sparse, shuffled, reversed, duplicate and incomplete pairs, i32 limits, raw extensions, role conflicts, argument rules and DAO shape. Each side also checks the same data, witness-vector digest and transaction length.

The original 27,920-byte Owned-Owner ELF has SHA-256 `2d0ee2005e43adefc216f3036627d763c480cf6169b370b573a01bbf83131af4`. The [historical reference directory](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505/ickb_diff/original_binaries) supplies this file and the 8,096-byte DAO with SHA-256 `704d2289f6b994ba30e36d3d25d4f882a78b7ab46e6e4934d911bf50abebe4ea`. The harness reconstructs the DAO genesis Type ID and checks the complete DAO Script hash `cc77c4deac05d68ab5b26828f0bf4565a8d73113d7bb7e92b8362b8a74e58e58`. Neither ELF is patched. Fourteen earlier Owned-Owner scenarios used a fixture-specific DAO identity. They remain part of the separate 187 historical rows.

The new fixtures use synthetic headers at blocks 1,554 and 2,000,610, the DAO header index witness on claim, and always-success user Locks. Each phase constructs its own resolved transaction. These cases measure Script behavior independently of the live set and capacity consensus. The upstream replay below also exercises consecutive phases and signatures.

| Selected group | Rust accept cycles | CellScript accept cycles | Rust reject cycles | CellScript reject cycles |
| --- | ---: | ---: | ---: | ---: |
| Request Type | 782,565 | 1,067,908 | 658,372 | 748,870 |
| Claim Lock | 895,039 | 958,816 | 585,479 | 543,882 |

The claim Type also runs and has its own `claim_type` observation on all 24 claims. It reproduces the corresponding Lock exit and cycles. The table counts one group per transaction. The canonical request used 44,905 versus 51,055 cycles. The canonical claim used 45,233 versus 44,740. Two ordered claim pairs cost 70,144 versus 77,889. Reversing their pairing order cost 70,144 versus 106,140. The translated 16-pair claim used 542,170 versus 520,771 for Rust.

| Program | ELF bytes | Code Cell CKB | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: |
| Rust release | 27,920 | 27,981 | 1,680 | 573,440 |
| Public compiler | 12,152 | 12,213 | 6,288 | 24,576 |

The [observer](../tests/support/observation.rs) checks the executing ELF digest and uses the same deployment and guest memory definitions as the [order study](MATCH_ORDER.md). This entry is 157 nonblank lines excluding full-line comments. The public artifact has 44 runtime ProofPlan records, 17 in the action, zero strict findings and [10 context reads](pair-effects.json). EffectFacts records no lifecycle or process operations. The standalone checker validates the emitted artifact and sidecars. A generic action deployed under two roles still requires independent bundle review.

## Upstream replay

With Rust 1.95.0 also installed, run `./scripts/pair-upstream.sh`. It first runs the four-revision byte comparison, original suite and vectors. It then uses the original test binary in an isolated directory containing three unchanged companion programs and the translated Owned-Owner program under the original filename. The loader selects these files via `CAPSULE_TEST_ENV=debug`. No upstream source, assertion or stored deployment digest is edited.

The release suite passed 266 tests with 2 ignored. With the replacement, all 53 [Owned-Owner tests](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/tests/src/tests/owned_owner) passed, including a signed two-phase secp256k1 claim. The [broader comparison](pair-upstream.tsv) passed 264 tests with 2 ignored and 2 failures. The 500-claim case passed the upstream 70 million cycle test. The output Lock size check preserves the observed rejection above 256 KiB by returning 255, seen as −1. This is a compatibility guard for the measured reference behavior.

The final command **returns a failure status** and preserves its report in the printed temporary directory. The two failures are material to handover.

1. The release identity test expects data hash `acc79e07d107831feef4c70c9e683dac5644d5993b9cb106dca6e74baa381bd0`. The translated `data1` program has data hash `f416129385697fd186e7f3d47909cce408e1235b69783ea1f6ffde055998e3cf`. Existing pairs still select the original program.
2. The [Rust allocator test](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/tests/src/tests/fuzz/reach.rs#L621-L634) expects a panic exit of −1 on 2,628 unmatched keys in a specific order. The translated implementation returns mismatch 8. Both reject. Later assertions in that test were not reached.

The upstream suite uses synthetic contexts, with some real signatures and additional consensus checks. Live DAO inclusion, both assurance modes, Recipe composition and deployment migration remain open. The routine public CI gate replays the 48 pairs. The broader comparison is an explicit local experiment.

## Compiler comparison

Run `./scripts/review-pair.sh /absolute/path/to/independent/compiler` with a checkout containing `3ebcd53b3ccdc004ea1a9878631c065d0890edfc`. This local development pin was unavailable from the public remote at review time. The script extracts committed sources with the separate review lockfile. The source, reference and all input layouts match the public run. See [the second set of measured rows](../composition/review/pair.json).

| Measurement | 1f465296 | 3ebcd53b |
| --- | ---: | ---: |
| ELF bytes | 12,152 | 12,208 |
| Peak stack bytes | 6,288 | 7,504 |
| Peak touched bytes | 24,576 | 24,576 |
| Accept cycles, selected groups | 2,026,724 | 2,027,460 |
| Reject cycles, selected groups | 1,292,752 | 1,293,488 |
| Runtime ProofPlan records | 44 | 57 |
| Strict findings | 0 | 0 |

All 48 primary exits remained identical. The newer compiler adds 14 cycles on 23 rows and 46 cycles on 25 rows. The 17 action records and EffectFacts count stayed constant. The [feedback register](../CELLSCRIPT_FEEDBACK.md) records this separately from upstream development. The older 0.17 scenario programs measured a different workload and remain in the [migration report](ICKB_MIGRATION.md).
