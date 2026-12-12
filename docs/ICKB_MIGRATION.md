# iCKB migration and revalidation

Measured on 2026-12-12 on the CellScript `0.40` branch. The compiler at
`3ebcd53b3ccdc004ea1a9878631c065d0890edfc` reports package version
`0.33.0-alpha.2`, Edition 2027, `cellscript-source-semantics-2027-0.33-authoring-v14`.
The branch name is not a compiler release.

**Decision.** Keep the [equivalence repository](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505)
at its historical pin. The Grand Translation Programme requires an independent
maintenance and handover boundary. This repository carries the migrated sources
and replay harness. The historical gitlink, matrix and claims remain intact.
The public build uses a different, published compiler revision. See the
[standalone results](EQUIVALENCE.md) for those measurements.

[Replay instructions](ICKB_REPLAY.md) · [Per-group measurements](ickb-groups.tsv) · [Project feedback](../CELLSCRIPT_FEEDBACK.md)

The [public group replay](HISTORY.md) subsequently reproduced the 38 selected success-group measurements at 1f465296. That comparison is limited to the observed scenario programs.

## Which baseline answers which question?

The [historical report](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/blob/9120a799eec0636f863fc11617a6e5f37bae1505/docs/CELLSCRIPT_0_17_ICKB_FINAL_REPORT.md)
and [claim gate](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/blob/9120a799eec0636f863fc11617a6e5f37bae1505/docs/CELLSCRIPT_0_17_ICKB_PRODUCTION_EQUIVALENCE_GATE.md)
include subsequent 0.18 work. The parent Git history contains the snapshots
before the benchmark split. Use commits and measured inventories instead of
inferring coverage from a filename, a branch summary or the Cargo version.

| Parent snapshot | Paired rows accepted / rejected | Other evidence | Stored status | Fresh model / differential tests passed |
| --- | ---: | --- | --- | ---: |
| `91ac6e73`, 0.17 release gate | 13 / 62 | 14 CellScript-only and 8 original-only rows | `NOT_PROVEN`, false | 5 / 105 |
| `36c4c366`, 0.18 protocol closure, still packaged as 0.17 | 37 / 150 | 22 separate supporting rows | `PROVEN`, true | 5 / 218 |
| `3ebcd53b` with child `9120a799`, before these checks | 37 / 150 | 22 separate supporting rows | `PROVEN`, true | 5 / 222 |
| Same compiler with this review's checks | 37 / 150 | two new arithmetic tests and one compiler test | fresh export `NOT_PROVEN`, false | 6 / 224 |

The two `PROVEN` records apply to the selected historical branch set. The
closure matrix names compiler `0be86497` and the mounted matrix names
`80707f96`. The ignored exporter ran separately and reproduced all 187 stable
execution records, including 45 distinct generated ELF hashes. Only the two
dynamic transaction context hashes per row were excluded from comparison.
The exporter inherits the stored source revision. Use the parent revision
above for this replay. No candidate replaced a reviewed record.

The manifest checker found zero issues across eight families and 14 branches.
Nine are in scope, the MetaPoint/OutPoint bridge is fixture-scoped, three
synthetic assumptions are retired (duplicate receipt, wrong owner, immature
redeem), and the owner-auth witness payload is out of scope. Manifest checking
reads committed evidence. VM execution is a separate gate. The six positive
and 18 negative model fixtures and two direct VM fixtures add no paired rows.

The harness generates **scenario-specific programs**. The reference side
uses DAO in 75 rows, iCKB Logic in 43, Limit Order in 49 and Owned-Owner in 20.
Sixteen Logic and fourteen Owned-Owner rows substitute the fixture DAO
identity in temporary reference bytes and record separate patched hashes.
Keep this distinction when assessing deployment identity. Successful
CellScript transactions peaked at 30,405 cycles and 599 serialized bytes.
Across all rows the maximum size was 700 bytes (budgets 100,000 cycles
and 1,200 bytes). The 150 rejection cycle zeros
are unavailable measurements. Do not include them in speed comparisons.

## Upstream changes

The original pin, reviewed source, audit suite and [upstream master as observed](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46)
have byte-identical `ickb_logic` (54,656 bytes), `limit_order` (34,200),
`owned_owner` (27,920) and `xudt` (33,696) release binaries. The original-to-latest
diff for `scripts/contracts`, `scripts/build`, `scripts/deployment` and `schemas`
is empty. DAO and secp256k1 are separate fixture dependencies. Replacing just
the four binaries in a disposable current checkout reproduced all 222
pre-change differential tests. There is no observed upstream contract change
to explain the cost deltas. Tooling, tests, audit material and vectors changed.

| Upstream revision | Independent upstream result |
| --- | --- |
| [`f7bbf7fe`](https://github.com/ickb/contracts/tree/f7bbf7fe691d449a68a4b973d3102b7af28b2c9b), original | Both legacy tests fail against its release bytes. `test_success` passes nonempty args and gets 5. `test_empty_args` expects 5 and gets 6. The release entry checks empty args before Script role. |
| [`454cfa96`](https://github.com/ickb/contracts/tree/454cfa966052a621c4e8b67001718c29ee8191a2), reviewed source | Release byte comparison only |
| [`31d593f1`](https://github.com/ickb/contracts/tree/31d593f163fc03ad2936976ccd9cafa514cc7252), audit suite | 214 passed |
| `567e95c9`, latest checked | 266 passed, exhaustive search and fetched mainnet replay ignored |

The two original test expectations conflict with the original release behavior
before any CellScript code runs. Upstream test counts measure its own coverage.
The latest suite uses different VM dependencies. Its timing is excluded.

The new [VM checks](../tests/ickb_diff/upstream.rs) append a test entry to a
private copy of each relevant model and send typed witness values through
the existing CKB test harness. All 24 deposit rows matched the upstream
discounted amount and rejected both adjacent amounts (72 executions).
Of 36 order vectors, two change occupied capacity and six have invalid
directions. The 28 comparable rows exercise ratio validation and the same
wide product-sum primitive as the model. Seventeen pass, six decreasing
values fail, and five insufficient fills pass this predicate before the
separate minimum-fill test. Products above 128 bits are included. These 100
executions cover arithmetic only. They do not extend the transaction claim.

## Execution cost and memory

Join on unique scenario, matching verdict, original binary hash, original exit,
named failure mode, transaction size and normalized fixture SHA-256. Of the
75 original paired rows, 56 keep the same normalized hash (11 successes and
45 rejections). Exclude the other 19, including both successful receipt mints.
The closure comparison retains 183 of 187 hashes including all 37 successes.
Four negative Owned-Owner inputs or outputs changed related type/data rules.
All shared scenarios retain their accept/reject outcomes.

Each row below sums **only the generated Script groups** across the selected
successful fixtures. Owned-Owner executes a Lock and a Type for one input
case. ELF bytes count each distinct SHA-256 once per cohort. Stack and page
figures are maxima per VM in bytes. The first three rows partition the fourth.

| 0.17 → current, identical fixture hash | Cases / groups | Cycles | Unique ELF bytes | Peak observed stack | Peak touched page bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| DAO and Owned-Owner, comparable guards | 6 / 7 | 90,543 → 72,105 | 36,448 → 12,416 | 67,168 → 1,632 | 16,384 → 12,288 |
| Deposit, stronger checks | 1 / 1 | 4,233 → 8,254 | 6,760 → 4,328 | 66,816 → 2,848 | 12,288 → 12,288 |
| Limit Order, stronger checks | 4 / 4 | 35,447 → 111,973 | 15,760 → 15,840 | 67,168 → 1,808 | 12,288 → 16,384 |
| All matched successes | 11 / 12 | 130,223 → 192,332 | 58,968 → 32,584 | 67,168 → 2,848 | 16,384 → 16,384 |

The closest guard comparison saves 20.36% cycles and 65.94% ELF bytes.
Across all 11, cycles **increase 47.69%** and ELF bytes fall 44.74%.
Deposit now checks full Lock and DAO Type identity and the receipt's
12-byte prefix, quantity and amount. Order checks full Script and master
OutPoint identity in place of narrower comparisons. A matching input hash
does not hold executed checks constant. The cost increase warrants a
same-guard comparison before attributing it to the compiler.

| 0.18 closure → current | Groups | Cycles | Unique ELF bytes | Peak observed stack | Peak touched page bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| DAO | 17 | 357,343 → 256,983 | 168,208 → 59,080 | 67,408 → 1,872 | 16,384 → 12,288 |
| Logic | 12 | 147,742 → 111,588 | 33,024 → 13,144 | 67,568 → 2,944 | 16,384 → 12,288 |
| Limit Order | 6 | 184,502 → 166,785 | 32,784 → 15,840 | 67,824 → 1,808 | 24,576 → 16,384 |
| Owned-Owner | 3 | 46,913 → 41,318 | 18,560 → 6,848 | 67,136 → 1,536 | 16,384 → 12,288 |
| All 37 successes | 38 | 736,500 → 576,674 | 252,576 → 94,912 | 67,824 → 2,944 | 24,576 → 16,384 |

All 38 groups use fewer cycles. Aggregate cycles fall 21.70%, the 22 distinct
ELFs shrink 62.42%, peak stack falls 95.66% and touched pages fall 33.33%.
Two runs produced identical sorted records for each snapshot. The observer
measures stack pointer displacement after argument setup and distinct 4 KiB
guest pages touched, including initialization and syscalls. Neither measures
host RSS, heap allocation or worst-case protocol memory.

Whole-transaction CellScript cycles move from 175,183 to 220,402 on the 11
and from 995,944 to 788,826 on the 37. Even reference-side totals change
(535,449 → 518,559 and 1,999,818 → 1,952,526) because transactions can
also include compiler-generated auxiliary Scripts. Never attribute these
totals to an upstream optimization.

## Whole specifications and verification

The current compiler rejects all three unmodified 0.17 files at missing
statement terminators. Reuse the child's existing Edition 2027 migration,
including explicit input sources, scoped aggregates, `new`, generic calls
and implicit Lock returns. See [the prior migration](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/docs/reports/0.36/SYNTAX_CONVERGENCE_IMPLEMENTATION.md).
The current models compile and pass independent artifact, source binding
and lowering checks. The transaction probes above do not execute these
whole-model ELFs.

| Model, 0.17 → current | Code lines | Source bytes | ELF bytes | ProofPlan entries | Strict issues |
| --- | ---: | ---: | ---: | ---: | ---: |
| Logic | 199 → 209 | 9,746 → 10,325 | 54,972 → 19,184 | 109 → 108 | 7 → 7 |
| Limit Order | 172 → 140 | 6,990 → 6,785 | 69,676 → 24,600 | 68 → 70 | 0 → 2 |
| Owned-Owner | 97 → 83 | 4,330 → 4,244 | 20,836 → 11,200 | 49 → 50 | 0 → 0 |

Whole-model ELF totals fall from 145,484 to 54,984 bytes (62.21%). Physical
lines excluding blanks and full-line `//` comments fall from 468 to 432
(7.69%) while source grows from 21,066 to 21,354 bytes (1.37%). The 77 entry
parameters remain. These are maintainability proxies sensitive to formatting.

The [compiler regression](../tests/ickb_benchmark.rs) switches off only
inlining. Standard builds save 624 bytes on Limit Order (25,224 → 24,600)
and zero bytes on the other two. Both configurations preserve each entry's
EffectFacts and the complete ProofPlan. This isolates one optimization's
size effect. It provides no blanket zero-cost guarantee.

Structured EffectFacts now describe context reads, lifecycle and process
operations for 11 Actions and four Locks, including 98 entry-level context
reads. The older scalar effect class did not provide this inventory.
ProofPlan status counts move from 22 to 24 `checked-runtime`, 197 to 195
`ckb-runtime` and seven to nine `runtime-required`. These are status
counts, distinct from evidence tiers. The strict policy
`--production --primitive-strict 0.16` accepts only Owned-Owner today.
Logic has six metadata-only xUDT
declaration/assertion records and one mint conservation gap. A 48-byte
model token cannot use the raw 16-byte amount helper. Both order
fulfilments require conservation evidence. The stricter findings could
reflect more explicit accounting. They do not demonstrate a VM regression.

## What transfers to an implementation?

| Surface | Reuse | Adaptation and acceptance boundary |
| --- | --- | --- |
| Logic and DAO | Conversion helper, header and witness cases, receipt prefix and group fixtures | Reconcile the model's positive quantity guard with accepted zero-quantity probes. Replace the self-comparison in `receipt_owner` with actual authorization evidence. Bind the real xUDT layout and discharge mint, burn and transfer obligations. |
| Limit Order | Wide value comparison, exact master and Script fixtures, both trade directions | Reconcile Type-only model fulfilment with Lock execution. Test occupied capacity, disabled directions and minimum fills including the model's remaining `u128` intermediate products. |
| Owned-Owner | Signed distance, OutPoint and filtered pair checks | Reconcile two protected inputs in `owned_unlock` with actual Lock and Type membership. Verify args, roles, data rules and authorization against unmodified deployments. |
| [ProtocolBundle](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/docs/CELLSCRIPT_PROTOCOL_BUNDLE.md) | Checked artifacts, typed roles, ProofPlan and EffectFacts | Bind a package and lock identity, actual deployed Scripts, code CellDeps, HeaderDeps, witness fields, outputs and capacities. Retain independent evidence for foreign ELFs. A reference binary hash cannot supply a CellScript lowering record. |
| Recipe | One transaction per resolved plan | Model deposit, subsequent header-backed mint and mature redemption at their own chain states. Bind each order fill and pair operation to actual groups, allocate exclusive amounts once and reject missing or conflicting bindings. Require signed replay before treating a plan as executed. |

No deployable iCKB package, admitted iCKB bundle, resolved iCKB Recipe,
mainnet replay, external audit or new production-equivalence claim follows
from this run. See the [feedback register](../CELLSCRIPT_FEEDBACK.md) for
the checks that would change these conclusions.
