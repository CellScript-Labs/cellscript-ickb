# Project feedback register

## Current default, compiler 43aa64ee

* High impact, resolved on the native Logic paths. Dropping a deposit header in a conversion or withdrawal previously surfaced the raw reader error. The optional DAO rate reader and explicit error now preserve upstream exit 2. Overflow guards preserve −1. Run `./scripts/logic-upstream.sh` to reproduce all 67 Logic tests and the one remaining release hash assertion.
* Medium impact, still measurable. On the [149 Logic pairs](docs/DEFAULT_040.md) the new program spends fewer group cycles but reaches 7,600 stack bytes against 2,784 in Rust. The diagnostic build with inlining disabled peaks at 6,560. Keep the same group and entry profile when measuring future frame changes.
* High impact, unresolved in the separate historical matrix. Run `./scripts/check.sh` to compare numeric outcomes in [187 rows](docs/differential.json). The 144 differing rejection codes preclude an exact failure ABI claim. The native programs have a separate numeric exit gate.

## Authoring v16 · Migration evidence

All 3 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

Each entry identifies the affected surface, observed impact and a check for
resolution. The component named in each row owns the follow-up. A test that
reproduces a limitation does not close it.

## PC-relative literal hash read · 2026-12-13

**High · independent artifact checker · corrected at [b36b56f88](https://github.com/CellScript-Labs/CellScript/commit/b36b56f88e635459ab1d92f69b0951c569ba6dce).**
At [a5c6ac439](https://github.com/CellScript-Labs/CellScript/commit/a5c6ac4395bf2309cb161cda4b8f1ee0cfbff757),
building the [Logic package](research/logic-admission/dual/Cell.toml) with
independent assurance produced V2420 for a valid 32-byte Script code hash.
The AUIPC instruction at 0x13f94 resolves to 0x17968 after its paired
addition. The read ends at 0x17988. Collapsing expanded branches shifted
the calculated start by 48 bytes to 0x17938, before the read-only segment
at 0x17948. Preserve the physical instruction address for PC-relative
calculations while retaining normalized control flow.

The [minimal reproducer](https://github.com/CellScript-Labs/CellScript/blob/b36b56f88e635459ab1d92f69b0951c569ba6dce/tests/artifact_checker/memory_hashes.rs)
exercises both branch paths in CKB-VM and still rejects one-byte shifts.
The [signed replay](research/logic-admission/pc-relative/) records the
new ELF digest, two deployments per implementation and the limits of this
result. Run `research/logic-admission/pc-relative/replay.sh --saved`.

## iCKB migration · 2026-12-12

[Review and revision pins](docs/ICKB_MIGRATION.md) ·
[Reproduction](docs/ICKB_REPLAY.md) ·
[Script group measurements](docs/ickb-groups.tsv)

The observations below compare parent `91ac6e73` (0.17), `36c4c366` (0.18
closure) and `3ebcd53b` with benchmark `9120a799`. No pass/fail regression
was observed on the 75 shared scenarios. Deployment and proof gaps remain.

| ID | Component and state | Finding and impact | Resolution check |
| --- | --- | --- | --- |
| ICKB-01 | Authoring · migrated | All three original files fail parsing on Edition 2027. The benchmark README describes older signatures, explicit Lock returns and earlier cost data. | Use the pinned migrated sources. Retain the 77 entry parameters, verify the current language contract and compile all three. Update historical commentary only with a coordinated child revision. |
| ICKB-02 | ProofPlan / Logic · open | Strict mode reports seven `PP0150` issues in both versions. Transfer, mint and burn each have a metadata-only declaration and assertion. The raw 16-byte xUDT helper cannot verify the 48-byte model. The seventh finding moved from mint output creation to token conservation. | Bind the actual token layout and amount domain. Require checked aggregate and mint evidence, negative group tests and strict acceptance without an exception. |
| ICKB-03 | ProofPlan / Limit Order · open compatibility change | A strict build passed in 0.17. Both directional fulfilments now have `runtime-helper-required` conservation findings. Treat the change as a production blocker even though the probes agree. | Verify both successor transitions and conservation with malformed output and value cases. Require strict acceptance and the same evidence across inlining settings. |
| ICKB-04 | Runtime diagnostics · open | Eight first errors changed since 0.17. Four share fixture hashes, four involve changed fixtures. Three differ from closure. See the exit inventory below. | Preserve named failure modes. Compare each failing group on identical inputs before making an exit-code compatibility guarantee. |
| ICKB-05 | Compiler cost / probes · open | Deposit cycles rise from 4,233 to 8,254. Four order cases rise from 35,447 to 111,973, distinct ELF bytes from 15,760 to 15,840 and peak touched bytes from 12,288 to 16,384. Full identity and receipt checks changed. | Compare equivalent guards and selected groups before calling this a compiler regression. Keep full identity checks and rerun the failure cases with any optimization. |
| ICKB-06 | Evidence tooling · source identity fixed in [731a4af52](research/candidate/), cost coverage open | Earlier export inherits compiler `80707f96` while the actual replay used `3ebcd53b`. Context hashes vary. Legacy failure zeros cannot measure rejection cost. The historic `PROVEN` bit has a limited scope. | Pin the actual producer separately, retain raw context hashes, label unavailable metrics and require independent review of any promoted candidate. |
| ICKB-07 | Logic model · open | Successful zero-quantity probes conflict with a positive quantity guard in the whole model. `receipt_owner` compares `claimed_owner` with itself. The manifest excludes the owner-auth witness payload. | Exercise actual receipt layout, zero and nonzero quantities, wrong-owner and witness cases on the complete entry. Require authorization evidence independent of caller assertions. |
| ICKB-08 | Limit Order model · open | Model fulfilments require Type role while the differential program executes a Lock. Wide product-sum checks leave `u128` intermediates in minimum-fill arithmetic. Twenty-eight upstream value checks cover one predicate. | Match deployed roles, capacity accounting and direction checks. Exercise minimum fill at wide boundaries and all excluded vectors with explicit construction or rejection evidence. |
| ICKB-09 | Owned-Owner model · open | `owned_unlock` assumes two protected group inputs. Pair probes use distinct Lock and Type roles. Passing strict metadata checks does not exercise this spend. | Bind real group members, lock args, signed distance, OutPoints, type and data constraints. Execute complete pair creation and spend including malformed cases. |
| ICKB-10 | ProtocolBundle / Recipe · open | No iCKB package, deployment-bound bundle or signed Recipe replay is provided by the benchmark. Thirty reference rows use patched DAO identity. Probe success cannot authorize a foreign ELF. | Require package and lock identity, independent artifact or external evidence, unmodified deployments and complete input, output, dependency and witness claims. Resolve one transaction per chain state and test missing, conflicting and reused resources. |
| ICKB-11 | Test isolation · mitigated | Sharing a Cargo target across the two historical snapshots with the same package version reused the 105-test binary. The closure inventory should run 218. | Discarded the shared-target run. Use separate targets and assert inventories. Keep `ickb_diff` serial per the [resource boundary](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/docs/CELLSCRIPT_TEST_RESOURCE_BOUNDARY.md). |
| ICKB-12 | Upstream fixtures · external | Both `f7bbf7fe` tests disagree with their release binary. Later audit and current upstream suites pass. The exhaustive and fetched-chain jobs did not run. | Keep the original failures reproducible with `CAPSULE_TEST_ENV=release`. Track additional chain and exhaustive evidence separately from CellScript comparisons. |
| ICKB-13 | Package tooling · existing lint | Strict Clippy for the iCKB targets stops at `src/package/local_dependencies.rs:209` on `collapsible_if`, outside the migration changes. | Re-run the two targets with `-D warnings` after the package owner addresses the lint. |

### First reported CellScript-side exits

| Scenario | 0.17 → current | Normalized input from 0.17 |
| --- | --- | --- |
| DAO witness input type missing / empty | 42 → 67 / 42 → 2 | Same |
| Order wrong asset, CKB to UDT / UDT to CKB | 42 → 38 / 52 → 38 | Same |
| Receipt group wrong xUDT binding | 48 → -52 | Changed |
| Second receipt malformed | 37 → 38 | Changed |
| Owned-Owner related type hash mismatch, input / output | 46 → 38 / 46 → 38 | Changed |

The closure comparison retains the two DAO differences and the xUDT
difference on equal normalized hashes. In the wrong-binding case a changed
Script hash affects Type group order. Isolated replay still observes
CellScript exit 48 at 8,652 cycles and xUDT exit -52 at 18,097 cycles.
The earlier 8,706-cycle observation belongs to a different compiler.

## Triage and standalone retest

**High** ICKB-02, 03, 07, 08, 09 and 10 affect production acceptance. **Medium** ICKB-04, 05, 06, 11 and 12 affect compatibility or evidence quality. **Low** ICKB-01 and 13 describe historical source and lint maintenance.

Use `./scripts/check.sh` for the current pin and the referenced historical procedure for the older snapshots. The standalone exporter now records the actual compiler from `compiler.rev`. Its comparison preserves the original producer and strips dynamic context hashes in memory only. The nine strict findings persist. The historical compiler checkout lint in ICKB-13 is outside the translated sources.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Follow-up on the Limit Order model · 1f465296

[Single-order Lock replay](docs/MATCH_ORDER.md) confirms that the existing generic occupied-capacity reads and wide comparison suffice for the selected path. The maximum amount and partial fill one unit short are captured in [paired results](docs/match.json). The old model's narrow intermediate and execution role are migration issues. No protocol-specific compiler facility is requested. The two outstanding Type-action conservation obligations still apply to that model.

## Bundle admission and external dependencies · Evidence update

The [settlement test](tests/settlement.rs) on compiler 1f465296 binds two native Lock packages and materializes a 788-byte transaction. Both metadata checks pass. PB200 and PB206 are enforced and the adapter rejects modified transaction fields. The original xUDT contributes 18,699 cycles in the successful trace. It remains a foreign dependency with no checked CellScript lowering. A portable Recipe needs to keep that provenance explicit and prevent a two-artifact structural check being read as assurance for all three executing groups. This is an integration boundary, with no VM defect observed.

## Root-specific bundle hashes · Medium · Open

[Unfiled issue candidate](docs/ISSUE_BUNDLE_PATHS.md) documents two local builds and a GitHub runner. At 1f465296 the source path changes the native bundle digest while all transaction bytes, exact handles and group measurements stay fixed. A portable identifier needs an explicit versioned contract. The current tests preserve native admission and verify the recorded portable fields separately.

## DEX compile cost · Low · Open

Run [the public and optional review commands](docs/ASSURANCE.md) on the same settlement. The independent order Lock from Nervina 749ec034 grows by 16 bytes and 21 cycles at 3ebcd53b relative to 1f465296. Both Developer and Architect select identical bytes on the review compiler. The Limit Order ELF and the original Type contribution remain unchanged. Compare the two DEX lowerings before attributing this to an optimization or assurance policy. Track this small change separately from the upstream protocol.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/match.json) for the [translated entry](src/match_order.cell). For example, `wide-short` returns 20 upstream and 49 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 31 verdicts agree, but 20 of 20 rejections have different numbers. These rows exercise the native match Lock separately from the historical model failures.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 4 | `wide-short` | 20 | 49 |
| 5 | `wide-loss` | 18 | 49 |
| 6 | `partial-short` | 20 | 5 |
| 10 | `maximum-log` | 20 | 49 |
| 14 | `less-value` | 18 | 49 |
| 15 | `both-decrease` | 17 | 5 |
| 16 | `both-increase` | 17 | 5 |
| 17 | `disabled` | 17 | 5 |
| 19 | `invalid-ratio` | 9 | 5 |
| 20 | `concave` | 11 | 5 |
| 21 | `empty-ratios` | 12 | 5 |
| 22 | `invalid-log` | 10 | 5 |
| 24 | `master-index` | 21 | 5 |
| 25 | `master-hash` | 21 | 5 |
| 26 | `bad-action` | 7 | 5 |
| 27 | `short-data` | 4 | 5 |
| 28 | `changed-asset` | 16 | 5 |
| 29 | `changed-info` | 16 | 5 |
| 30 | `missing-type` | 13 | 5 |
| 31 | `nonempty-args` | 5 | 38 |

## Live order replay · Evidence update and low-severity host warning

At 1f465296 the [local node](docs/SIGNED_NODE.md) accepted the exact materialized settlement after two signed orders. This narrows ICKB-10 for the order path. The live run retains a foreign xUDT verifier and does not establish a signed Recipe for the whole protocol.

After preparation, run `cargo test --locked --manifest-path node/Cargo.toml` on Rust 1.97.1. As in [the Nervina runner](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/CELLSCRIPT_FEEDBACK.md), the compiler emits a deprecated GenericArray::as_slice warning in src/cli/commands.rs at line 1402. Both offline tests pass. Review the supported digest slice API to keep downstream builds warning-free.

## ICKB-09 follow-up · Separate native entry

The [new program](src/pair.cell) verifies the two roles on the actual raw data. [All 48 pairs](docs/PAIR.md) agree on verdicts and numeric exits, including 24 separate claim Type measurements. The original model and its witness assumptions remain preserved. Node replay and independent role admission for the new entry remain open.

## ICKB-14 · Medium · Prefix reads through the MetaPoint helper

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Rust 1.97.1. An initial implementation used the generic filtered helper on both sides. The upstream suite passed 29 of 53. Twenty-one failures involved different error codes. Three valid scenarios failed with 34, including the two trailing-byte tests and an owner with additional order data.

For a focused reproduction, use the following call in a copy of the `verify` action before checking outputs. Use the [DAO Script hash](docs/PAIR.md) as the `Hash` value. Run the `trailing` request in [the harness](tests/pair.rs) with a six-byte owner payload `ff ff ff ff 51 25`. Compare with the four-byte prefix alone. Use the analogous `source::input(0)` call on the claim.

```cell
ckb::require_type_lock_metapoint_pairs_from_i32_data_filtered(source::output(0), 0, dao_hash, 2);
```

The pinned Rust reader accepts a complete i32 prefix. The helper rejected the longer data with 34. The [current entry](src/pair.cell) explicitly checks a minimum size and reads `cell_data_u32_le` before interpreting the signed distance. The result is 0 on both sides. Clarify the exact-length and prefix contracts in the generic helper documentation and test both syscall length paths. No relaxation of unrelated data constraints is requested.

## ICKB-15 · Medium · Pair verification cost

Run `./scripts/check.sh` and [the isolated compiler comparison](scripts/review-pair.sh) on the two pinned builds. The same 48 primary groups cost 1,472 additional cycles in total on 3ebcd53b. ELF size grew by 56 bytes, peak stack by 1,216 bytes and runtime ProofPlan count by 13. All exits match. Compare frame allocation and lowering while retaining all provenance checks. The [per-row comparison](docs/PAIR.md#compiler-comparison) isolates this regression from protocol changes.

The implementation itself also has an independent scaling limit. The first nested scan exceeded the upstream 500-claim cycle limit. The linear path now passes that case. Arbitrary permutations still use repeated scans. Measure bounded ordered collections against that path before selecting a replacement. The remaining allocator-specific difference is recorded in [the full comparison](docs/PAIR.md#upstream-replay).

## ICKB-16 · Medium · Numeric business exits and bundle metadata

With 1f465296, compare the `short` case in [the pair test](tests/pair.rs) with `src/pair.cell`. Explicit `u64` returns preserve the upstream value 4 for malformed data. The same integer can identify a generated runtime error on a different path. The SDK should report the verified location and exit origin before assigning a diagnostic name. The [order comparison](docs/MATCH_ORDER.md) still has numeric differences. Preserving upstream codes requires explicit control flow and does not prove their meaning to a client.

## Signed order assurance · Evidence update

Run the [committed settlement comparison](docs/ASSURANCE.md#replay-a-committed-settlement) with compiler 3ebcd53b. Both assurance modes bind the deployment and reconstruct its 788 bytes. Duplicate or reordered actions and incorrect admission paths fail. The case resolves the synthetic-only evidence gap for this order match at this pin. The independent xUDT and unimplemented protocol roles remain outside the assurance claim.

The 21-cycle DEX increase also appears in the committed transaction, from 101,778 to 101,799 whole settlement cycles. The review host lock adds base64 to the artifact checker. A low-severity `GenericArray::as_slice` warning remains in the CLI at line 1418 with the review node lockfile. The saved and live commands keep the two sets of compiler expectations separate.

## ICKB-04 follow-up · Medium · First rejection changes across archive revisions

Run `./scripts/history.sh` and inspect `matrices.archive_main.changed_exits` in [history.json](docs/history.json). The two committed archives at 0e18ccd9 and 9120a799 differ on six first CellScript-side errors with identical normalized fixture hashes. The receipt binding and two DAO witness rows overlap the earlier findings. Three more deposit rows with nonzero, short or long DAO data previously returned -19, -4 and -4. Each now returns 11. The original exits and the decisions remain unchanged. These are historical matrix observations. They do not isolate the compiler from the fixture programs, guards or Script scheduling.

The [public replay](docs/HISTORY.md) at 1f465296 checks the pinned 187-row matrix separately from the group-cost comparison. It confirms all 38 measured success groups of the local 3ebcd53b review. Preserve the failing Script identity and named condition alongside each numeric exit in developer tools. Compare execution order and exact programs before assigning a compiler regression.

## Owned-Owner compiler comparison · Medium · 2026-12-12

[Reproduction, measurements and replay files](docs/development-040/README.md) cover 48 paired cases. Expected stable verdicts and bounded resource costs on identical sources. Compared with `1f465296`, both local development builds `3ebcd53b` and `5ee88b677` preserved every exit but changed the program and its costs. The two development executables match each other byte for byte. The stack high-water mark rose by 1,216 bytes. Compare live frame slots on the claim path and isolate the first lowering change that adds stack pressure. The public fixtures remain pinned. Their exact cost snapshots reject the development output.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 6 application transactions and 10 slots, including 0 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## Settlement cost assumed constant across deployments · Medium · Fixed in the harness

The [second transaction set](docs/settlement-variant.json) reproduced a false rejection with public compiler `1f465296` and CKB 0.207.0. The original transaction used 128,596 cycles. The old receipt checker expected the synthetic fixture's 128,581. Both fills have the same witness bytes. The [group replay](docs/SIGNED_NODE.md#two-archived-deployments) isolated a 15-cycle change in the original arm's xUDT Type. Neither Lock changed its measured cost. This is an evidence error in the research harness. No compiler regression has been established.

Run `./scripts/compare-settlement.sh`. The [new checker](node/src/costs.rs) measures all three groups against each deployment's actual posted inputs, checks their sum against whole-transaction Script verification and compares that exact total with the receipt. The synthetic snapshot is unchanged. An altered receipt carrying the other run's total fails. `./scripts/node.sh` now applies the same verification to fresh receipts.

The new verifier dependency requires consistent host versions. The initial ckb-verification 1.2.1 selection referred to a transaction error missing in the pinned ckb-types 1.1.1. Mixing ckb-verification 1.1.0 with ckb-script 1.2.1 also failed to build. Both test harness locks now match the successful controlled measurement versions for these dependencies. The version issue occurred in the host toolkit.

## ProtocolBundle pre-signing check · High for SDK integration · Fixed locally

The [settlement](docs/SIGNED_NODE.md) checks both admission modes and reconstructs the full transaction. The fill itself needs no additional signature. Reviewing the transition to signing for other transactions uncovered a separate ordering issue in the [pinned SDK adapter](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/lib.rs#L2066). This repository retains its public compiler pin. No claim about an incorrect iCKB signature or a node accepting different bytes follows from this test.

In a CellScript checkout containing the fix, run the following host test against the CKB SDK 5.1.0 dependency.

```bash
cargo test --locked -p cellscript-ckb-adapter --lib protocol_bundle::tests::recovery::unlock_checks_the_complete_unsigned_transaction_before_sdk_dispatch -- --exact
```

The test prepares a one-input transaction, replaces a two-byte Lock placeholder with another of the same length, and separately appends an empty witness. Both variants retain the raw transaction hash. The unmodified transaction should reach the dummy dependency provider. Both modified transactions should stop before SDK dispatch. With the regression test alone on local development revision `5ee88b677`, the equal-length change reached the provider. Signed evidence already rechecked the input after the SDK returned.

Local CellScript change `f0eb0bc07` checks the prepared raw hash, serialized hash, size and preparation state before calling SDK unlockers. The same test now passes all three cases. The evidence check after signing remains in place. This change leaves the wire format and [raw witness encoding request](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) separate. No fallback accepts transactions whose bytes changed after preparation.

## 0.40 follow-up · observable rejection order

**High impact for protocol compatibility.** The public compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` preserved the decision but lost the expected exit in 20 of 52 rejected cases. Replaying the unannotated source on the immediate control and development builds retained those failures. The [mapped trial](research/failure-abi/) on `788968d6f1bdc04d3e7ba85af533309e0ecf8112` restores all 79 selected exits. The upstream programs and fixtures remain pinned. This is an opt-in result for [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).

Compare a one-shannon shortfall and a one-token-unit shortfall. Replay the wide boundary corpus. Retain the checked arithmetic and test the precedence of ratio and exponent errors before replacing the quotient expressions with a wider intrinsic.

**Performance and maintenance.** Order matching adds 2,904 ELF bytes and 1,648 stack bytes while saving 9,596 accepted cycles in aggregate. The unchanged pair entry has identical costs on the two development builds. The older public build has separate measurements. The strict no-increase target remains open. Measure each new precondition separately before claiming zero overhead. Use the [commands and raw data](research/failure-abi/README.md) to repeat the comparison. The ordinary build cannot run the development comparison until its compiler is available independently.

## Frozen raw witnesses and dual admission

**High impact for composition.** On the public compiler an empty byte slot or a protocol-specific witness cannot be assumed to be a WitnessArgs table. Rewrapping it changes the signed preimage. The [reproduction](research/witness-transport/) uses compiler c4a998a866828cec0de1178e6cda8c3317b345a0. Both admissions preserve 318 slots byte for byte. Each rejects all 226 changed raw commitments. Keep layout selection explicit even for values a table decoder accepts.

One writer, a bound schema, the complete slot commitment and a common signing domain are required for this transport. The 100 already signed raw fields remain immutable. Mutable seal authoring is unresolved. A future implementation must bind the signer and range, preserve every other byte and revalidate the final signed transaction. The two-Lock settlement itself uses ordinary witnesses and independently matches the submitted 788 bytes under both admission policies.

## Helper frame growth · Medium · Local compiler fix under evaluation

Run [the four-build comparison](research/function-frames/) on `src/pair.cell`. The selected-entry inlining cap at `c67b144da` separated `in_order`. Peak stack rose from 6,288 to 7,504 bytes, with 3,320,948 cycles across 48 primary cases. Keep the cap for bounded frames. Reserve temporary and scratch storage only where required. Candidate `7d1388acf` reduces the peak to 4,384 and total cycles to 3,317,006. All observed exits, the complete control ProofPlan and the action EffectFacts remain stable. A new ELF changes deployment identity. The candidate remains a separate development experiment.

**High · Checker constraint during development.** An initial attempt dropped an implicit scratch reservation used by fixed-record indexing. The independent checker returned V2420 on the compiler's zero-cost abstraction test. The candidate retains that reservation even on the local copy path. Repeat the compiler's `zero_cost_abstractions` and `stack_layout` suites before integration. Preserve the checker rule and compare per-case costs on further compiler revisions.

## Logic checks and diagnostics · Public compiler 1f465296

Run `./scripts/logic-upstream.sh` on [Logic](src/logic.cell). Compare [the unmodified tests and plan inventory](docs/logic-upstream.json) with the [interpretation and scope](docs/LOGIC.md). All observations below apply to compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` and upstream `567e95c96883b3daa69ba6ad41f89b4df4f1cd46`.

**Medium · Failure identity.** Omit a committed header from receipt conversion or withdrawal. The Rust implementation returns 2. The CellScript [input rate helper](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/src/codegen/runtime/dao.rs#L71-L126) maps the load failure to `DaoFieldMalformed` (46), which also identifies an insufficient field. Overflow of a `u128` sum returns 49 where the reference panics with −1. Both profiles retain rejection in every reported case. Track distinguishable runtime causes and optional nonzero mappings under [#143](https://github.com/CellScript-Labs/CellScript/issues/143). Native acceptance requires rejection. Clients expecting exact error codes need separate compatibility evidence.

**Failure identity update · 0.40.** [Compiler e6ac046b2](https://github.com/CellScript-Labs/CellScript/commit/e6ac046b23d53e80557bd81ebee8beaf002d85d1) exposes `ckb::input_has_header(cell)`. Remove the deposit header from a signed conversion or withdrawal request in the [paired replay](research/input-headers/). The revised guards produce the original exit 2 for all eight missing-header cases. The added probe costs 629 cycles per successful rate read, 272 bytes of program code and 16 observed stack bytes. A single checked rate read with a distinct missing-item outcome could avoid the second syscall. Keep the rejection order, verify both roles and measure successful and missing-item paths separately. Arithmetic overflow still has a separate diagnostic.

**Single-read update · 0.40.** [Compiler 532fbcebb](https://github.com/CellScript-Labs/CellScript/commit/532fbcebb86752be63f146925c7b45292c3c163e) returns an optional DAO rate. In the [single-read replay](research/optional-rate/), a required variant maps only the absent case to exit 2. Conversion saves 468 cycles and withdrawal saves 472 relative to the preceding guard. Missing-header paths cost 46 and 42 more cycles respectively. The ELF grows by 80 bytes and observed stack by 64 bytes. Keep measuring the cost of receiving a packed enum. The two wrong-owner Type groups retain their own exits and the new deployment now reports Logic first, like the original.

**Medium · Inlining trade-off.** Compile the same `verify` with and without `OptimizationPass::Inlining`. The default ELF grows from 28,664 to 31,600 bytes. Recheck helper duplication on the matched script groups with identical rejection coverage before changing the heuristic. Inlining also changes ProofPlan record counts from 71 to 50. The 14 context reads and 29 projected runtime capabilities agree. Compare complete plan digests per profile and retain origin and scope for audit.

**Low · Fixed-width assembly.** `token_hash` constructs a 36-byte argument from a 32-byte script hash and four flags. This implementation spells out 32 indices. A checked, constant-width concatenation or a documented equivalent could reduce the manual indexing surface. Verify identical bytes, script hashes, costs and compiler diagnostics for a wrong width.

**Evidence update for ICKB-02 and ICKB-07.** The independent entry passes strict metadata validation and uses actual receipt, deposit and token data. Upstream tests preserve the distinct effects of weak and signed receipt Locks. The historical seven Logic findings and two Limit Order findings still apply to the archived models. This new implementation keeps explicit transaction-wide accounting. General conservation proofs remain open.

## Signed Logic admission · 0.40 review

Use the [replay](research/logic-admission/) with compiler `c4a998a866828cec0de1178e6cda8c3317b345a0` against the public `1f465296582894c0269e890a6fd05c8f9fc1e1b8` ELF. Both compilers emit 31,600 identical bytes. All three ledgers use actual signed transactions. Developer and Architect agree on every admission decision.

**High · One program in two CKB roles.** The [Data2 run](research/logic-admission/withdrawal-data2.json) materializes all 640 deposit bytes and 562 conversion bytes. Its 716-byte withdrawal spends a Logic-locked input at index 0. There is no Logic Type to select. Developer rejects the Lock plus Action pairing under `src/protocol_bundle/compiled.rs` and Architect rejects the same pairing in `src/protocol_bundle.rs::validate_entry`. The generated SDK exposes only `action verify`. Preserve the rejection until a checked deployment contract can bind one ELF to both roles, including the same script hash, explicit coverage and entry semantics in both assurance modes. Test an absent group, wrong head, unrelated Lock, conflicting declarations and the actual signed withdrawal. Splitting this issuer into unrelated code identities would change the protocol.

**High for direct interoperability · VM profile.** Compare [Data1](research/logic-admission/withdrawal.json) with [Data2](research/logic-admission/withdrawal-data2.json). Both Data1 Type admissions reject the deployment at the target profile check. This is a correct refusal. `src/lib.rs::TargetProfile` requires VM 2 and Data2 for direct deployment. The independent checker enforces the same rule in `crates/cellscript-artifact-checker/src/checker.rs::validate_ckb_vm2_target_contract`. The [node selects different VM versions](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L900-L930). Keep Data1 available for foreign scripts. A native V1 target would require independent instruction, syscall, ABI and lowering checks. The separate Data2 trial kept xUDT Data1, changed the owner identity and signed again.

**Composition scope.** The 493-byte transfer runs only external secp256k1 and xUDT scripts. Neither admission accepts a bundle containing zero native artifacts. Retain the external transaction as evidence and resolve its output exactly for the next step. An external-only transport API must distinguish byte preservation from checked artifact admission.

**Metadata progress.** [Selector inventory](research/logic-admission/proof.json) distinguishes eight selector entries on schema 80, including dynamic loop and conditional selectors, versus four constant-zero entries on schema 79. The 14 inferred reads and ELF bytes agree. Keep the exact ordered selectors in regression checks. The historical strict findings concern separate models.

### Shared DAO witness and maturity · High for wallet integration · 2026-12-13

Reproduce with [the full withdrawal trial](docs/SIGNED_LOGIC.md#full-dao-maturity-on-the-original-integration-spec), compiler `1f465296` and node `f7fa4436`. On each Data1 chain the wallet and the original DAO share one WitnessArgs. The recovered signature must cover the deposit header index. With identical raw transaction hash, changing just that index after signing fails the original Lock. The [independent replay](node/src/logic_receipts.rs) rejects the mutation. Preserve every covered field during signing and verify the final bytes with the actual Lock and DAO. The final spend has no executing CellScript program and uses the external route.

Script-only execution succeeds before maturity on both chains. The node rejects those same signed bytes as immature in its pool, then accepts them at the epoch boundary. Keep script evidence, contextual acceptance and block commitments separate in Recipe and wallet status. This is a demonstrated integration requirement. The trial neither changes DAO consensus parameters nor provides native Data2 evidence.

**Data2 follow-up.** The [second full run](docs/SIGNED_LOGIC.md#full-maturity-with-data2-logic) reproduced the shared WitnessArgs mutation, early contextual refusal and mature payout on two more chains with Data2 Logic. The same holder signature must bind the header selector even when the active scripts are entirely external. Both chains paid 108,614,137,789 shannons. Retain the role limitation for the Logic Lock and the external-only classification for the final redemption. The receipt replay now checks five trial shapes, equal final amounts and tampered maturity boundaries on both profiles.

### Signed Logic follow-up · Explicit Lock and Type · 2026-12-13

**High · Resolved for the declared entry.** [CellScript 108a90a27](https://github.com/CellScript-Labs/CellScript/commit/108a90a279bd722df319b98f60a133286c75fa2d) accepts a named transaction-absolute artifact with a single parameterless status Action and explicit Lock and Type context. Run [dual/replay.sh](research/logic-admission/dual/replay.sh) to compare against the previous role mismatch. On a new Data2 deployment, both modes reproduce all 716 signed withdrawal bytes, preserve raw empty slot 0 and retain the signer in slot 1. The ordinary Type declaration emits the same code under this compiler with a different typed contract. The earlier issuer, the Data1 restriction and the external-only boundary remain unchanged. The wallet signed outside the generated builders.

**Medium · Logic stack use.** Each [group trace](research/logic-admission/dual/groups.jsonl) shows a 7,328-byte observed stack span in CellScript against 2,784 bytes in Rust, a 4,544-byte gap. This is a cross-language difference. A compiler regression would require matching measurements on the same source across revisions. Profile live ranges and frame reuse before changing lowering. Preserve group exits, measured cycles, typed metadata and the complete signed transaction on each deployment.

### 0.40 integration check · Compact scalar frame rejection · High · 2026-12-13

During the dual-role compiler review the broader backend gate at `f63b658c4` rejected the document and pool instances with V2420. This happened in the compiler's external codec tests, outside the iCKB transactions. Reproduce on `108a90a27` with `cargo test --locked -p cellscript --test frozen_interface instance_`. The four- and eight-argument wrappers receive their parameters in 32 and 64 bytes. Each reuses an argument slot for a later boolean result. The checker interpreted that final local ID as an additional simultaneous spill and rejected both valid entries.

[The checker change](https://github.com/CellScript-Labs/CellScript/commit/6e44386868ec47ae9fad944c1b24ecc60893347f) keeps the initial register, offset and frame checks and allows dense scalar temporary identities without Cell bindings. The [regression](https://github.com/CellScript-Labs/CellScript/blob/6e44386868ec47ae9fad944c1b24ecc60893347f/tests/policy_artifact_checker/witness_decoding.rs) changes a spill and rebinds invalid source IDs. All 49 frozen-interface and 86 policy-checker cases passed locally. This check does not certify body lifetimes. Keep the [signed Logic pin](research/logic-admission/dual/compiler.rev) separate so the earlier deployment and its results remain reproducible.

The [second signed pair](research/logic-admission/dual/#independent-replication) also reproduces the 4,544-byte stack gap and the six group costs. The whole-transaction variation includes the external-only transfer. Make performance claims at the measured script-group boundary.

## Historical matrix and Type group order · High for backend acceptance · 0.40

Run [the receipt comparison](research/receipt-order/) at 80707f96f and b52e7e278. The 6e4438686 backend run reports 173 exact matrix failures against benchmark 9120a799. Re-exporting before and after the witness-count admission fix preserves all 187 stable execution records. Compared with 0.36, one and two receipts with a wrong xUDT owner each change the first transaction exit. Both Type groups still reject individually with 48 and −52. A changed executable moves the receipt group across the xUDT group in hash order. Four Owned-Owner fixtures also bind new related Type hashes.

Retain the exact transaction comparison, require both group observations and review the new identities and resource measurements before any coordinated re-pin. Separate the measured compiler revision from the historical source field inherited by the candidate exporter. The signed native Logic and explicit dual-role studies use independent artifacts.

## Dual-role admission · 0.40 revalidation at b52e7e278

Rebuilding the [Data2 dual-role study](research/logic-admission/dual/) preserves the original 31,528-byte Logic program and the two admission projections across deposit, mint and withdrawal. External-only transfer remains outside artifact admission. These are the same signed transactions as the 108a90a27 study. The observed first-error changes in the historical mint fixtures have separate coverage.

**Backend follow-up at b52e7e278.** The full gate stopped at the same 173 historical comparisons. The [log reconciliation](research/receipt-order/#backend-failure-reconciliation) verifies each failing scenario against both the pinned and measured ELF hashes. It also checks the suite totals. The 187 decision pairs agree. The two first-error changes still require explicit review along with the other evidence changes. Keep the historical reference and claim flags intact.

## ICKB-06 follow-up · Candidate attribution · High for evidence review

At 65fc333cd, run the ignored `measurement::export_candidate_matrix` test against the 9120a799 reference and inspect `equivalence_evidence.cellscript_source_commit`. It still reported 80707f96f. A reviewer needs the source tree present during measurement and a separate identity for the actual runner. An enclosing repository must never supply a missing revision.

The [independent replay](research/candidate/) checks 731a4af52, a modified copy and archives. It verifies the raw candidate, lockfile, reference, claim and runner hashes. The current compiler tests also check individual receipt and token exits. All 187 stable rows and four group observations match the earlier experiment. The regular strict suite at 731a4af52 still has 173 mismatches, 51 passes and one ignored exporter. No approval or reference change follows from these measurements.

Unmeasured rejection costs outside the group probes remain unknown. The candidate receipt documents the observed checkout and executable. Independent builds and review are still needed for a claim about their relationship.

## Dual-role admission on 48f9aa41b

Replaying Data1 alone reached only target-profile and empty artifact
refusals. The [paired Data2 replays](research/dual-sdk/) use two
independently signed deployments of the same executable. Both SDK modes
bind the withdrawal to the Lock role and reproduce the original slots
and signed bytes. Keep the deployment hash type in the test matrix even
when the program digest stays the same.

## Authoring v16 differential matrix

**High, remains open for baseline review.** At [e4e1b0984](research/v16-candidate/compiler.rev)
the two [fresh exports](research/v16-candidate/) agree on all 187 rows
with the earlier research measurements. The ordinary compiler suite
still demands the reviewed historical artifacts. The changed identities
and both first-failure differences remain visible. Keep the original
claim manifest isolated from this research record. A baseline decision
requires independent review of the new executable identities.

The [fixed hash checker rerun](research/v16-candidate/#fixed-blake2b-checker)
at `97d7eacd5` preserved every stable execution field and both differences
in first failure. The historical benchmark still requires a separate
decision on the new research observations.

## Benchmark review at 498086a9d

**High for backend acceptance.** Run
[`research/v16-candidate/replay.sh --rehearse`](research/v16-candidate/#rehearsing-a-matrix-change)
to check all 173 historical failures against the old and new executable
hashes. The candidate reproduced 187 differential cases in a disposable
checkout. Both production claim checks rejected it as expected. Keep the
strict checks in place while reviewing the executable changes and the
two transactions whose first failing group changed. Publishing a reviewed
benchmark requires a separate decision.
