# 0.40 Failure ABI trial · iCKB order matching and Owned-Owner

**79/79 verdicts and signed exit bytes match.** Of 52 rejected pairs, 32 matched the original exit on the control and 52 matched after the migration. These are observations for the archived inputs. Full protocol equivalence remains unproven.

The Owned-Owner executable is a control. Its 48 pairs already agreed. Order matching now rejects ratio and logarithm errors before arithmetic and performs a group input Lock check. For a positive bound and multiplier the wide comparison uses quantity > (bound − 1) / multiplier. This avoids a product that could exceed u128. The opposite inequality uses a floor quotient. Additional [wide cases](candidate/wide.json) cover 2^64, u128::MAX, exact rounding and first-failure order. Five succeed and nine reject. They stay outside the main denominator.

This [opt-in source](source/) tests [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143) against [the baseline](https://github.com/CellScript-Labs/cellscript-ickb/tree/61e46753dfb0f6941826c3c8e16e64d430875a2a). It retains the upstream reference `567e95c96883b3daa69ba6ad41f89b4df4f1cd46`. New code is [MIT](../../LICENSE). See [attribution and authorship](../../NOTICE.md).

## Measurements

| Corpus | Arm | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| pair | upstream | 16 | 32 | 1677604 | 1243851 | 27920 | 1680 | 573440 |
| pair | control | 16 | 32 | 2027460 | 1293488 | 12208 | 7504 | 24576 |
| pair | mapped | 16 | 32 | 2027460 | 1293488 | 12208 | 7504 | 24576 |
| match | upstream | 11 | 20 | 661592 | 950104 | 34200 | 6512 | 585728 |
| match | control | 11 | 20 | 370847 | 514503 | 9752 | 4256 | 24576 |
| match | mapped | 11 | 20 | 361251 | 479508 | 12656 | 5904 | 24576 |

Cycles sum the recorded CKB-VM group executions by outcome. ELF size, peak guest stack and maximum touched bytes describe the selected program. Touched pages are a memory proxy. Group cycles include executed dependencies. See the [control](control/), [candidate](candidate/) and [report](report.json) for per-input records, code-cell capacity in shannons, hashes and source sizes. The [locked project](../../Cargo.lock) fixes the VM dependencies. Deployment hashes and signatures may change between arms.

Order matching adds 2,904 ELF bytes and 1,648 stack bytes while saving 9,596 accepted cycles in aggregate. The unchanged pair entry has identical costs on the two development builds. The older public build has separate measurements. The selected cost comparison misses the [no-increase target](BUDGETS.md).

| Entry | Physical lines | Error identities | Failure records | All proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| pair | 181 → 181 | 0 | 0 | 66 → 66 | Unchanged |
| match_order | 81 → 121 | 14 | 25 | 33 → 60 | Changed |

The compiler control `72c1bc7fa3f55c1218201bde1395682c7289fad6` and the development compiler `788968d6f1bdc04d3e7ba85af533309e0ecf8112` yielded byte-identical replay JSON for unannotated sources. The public baseline uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The mapped comparison includes extra protocol checks. It does not isolate the cost of a constant rejection instruction. Error identities belong to the module. A runtime failure may share an exit byte with a business error.

The [harness](harness.patch) runs the independent artifact checker against ELF, lowering record, source map and metadata. It compares the entry effect sets, error catalogue, proof counts and failure identities with the report and requires zero strict issues for the listed entries. EffectFacts retain context reads, lifecycle operations and process operations. First failure belongs to control flow. Only differential execution checks the observed upstream ordering.

## Signed node execution

The signed trial is the composed order path. Deployment, signed posting, joint fill and a subsequent token spend committed on each leg. Six paired negative checks agree. A short payment returns 18 and a short token transfer returns 12. These replace the former translated exits 49 and 5. Owned-Owner is outside this signed comparison.

[signed.json](signed.json)

The [node checks](node.patch) use a disposable CKB 0.207.0 chain at [the pinned revision](../../node/ckb.rev). They compare the failing group and signed exit. These counts stay outside the VM sample totals. Each implementation has its own deployment identity. No production deployment is implied.

## Cross-protocol settlement

The [four replacement runs](candidate/replacements.json) use 788-byte transactions with a pinned xUDT program. The original pair costs 128,581 cycles. Replacing only iCKB costs 99,271, replacing only the DEX costs 129,869 and replacing both costs 100,559. Every configuration has the ordered group exits `[0,0,0]`, `[18,0,0]`, `[0,12,0]` and `[0,0,-52]`. The deployment hashes change. The [portable ProtocolBundle observation](candidate/settlement.json) describes materialization and separate VM executions. The [signed trial](signed.json) has independent chain receipts.

The DEX [source copy](composition/order.cell) comes from [the independent Nervina translation](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/a2894112b50f4030290d9dfa7a59e606e4ea9274/research/failure-abi) under its [MIT license](composition/LICENSE). Nervina Labs and the [upstream authors](https://github.com/nervina-labs/ckb-dex-contract/commits/87ad26c74958bbc95d458df9133cdc32bfcd386d) own the original DEX work. The original binary is built separately. The trial leaves the [historical iCKB research repository](https://github.com/CellScript-Labs/cellscript-ickb-equivalence) and its 187 scenarios intact. The separate Logic and Limit Order models still have seven and two open proof obligations respectively.

## Reproduce

Use a full clone including [the baseline commit](baseline.rev) with the [project prerequisites](../../README.md). The public workflow runs the historical program and [archive checks](../../tests/failure_abi_evidence.rs). The following commands also require clean local compiler checkouts. The development revisions were unpublished at measurement time. Use the pins in the report for exact reproduction. A newer checkout is a regression experiment and may fail the byte comparisons.

```sh
research/failure-abi/replay.sh /path/to/control --control
research/failure-abi/replay.sh /path/to/development --candidate
CKB_BIN=/path/to/ckb research/failure-abi/replay.sh /path/to/development --live
```

Each invocation extracts the recorded translation commit under `target/`, applies a checked patch and builds with a separate Cargo target. The control compares the unannotated measurements. The candidate also checks saved node receipts. The live mode collects and verifies new receipts using the mapped programs. Preserve the reported files before cleaning that trial directory.
