# Native iCKB on CellScript 0.40

[Compiler ff66ab05](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d) builds the default programs from [src](../src/). [Nervina](../nervina.rev), [upstream Rust](../upstream.rev), [CKB](../node/ckb.rev) and the original [matrix](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505) have independent pins. The changed ELF, Script and xUDT issuer identities require separate deployments. These are research transactions on disposable chains. They establish neither production equivalence nor an upgrade path for existing assets.

## Native pairs

Each figure compares the same fixed cases with deployment-specific code references. Cycles cover the selected Script groups, including rejection paths. Stack is the largest observed displacement of the stack pointer. Touched bytes count distinct guest pages. The estimates in these fixtures reserve 61 bytes in addition to each ELF for the Code Cell. The separate signed deployment in the [dual-role study](../research/logic-admission/dual/) reserves 100 CKB above its ELF.

| Group | Exact numeric exits | Rust cycles | CellScript cycles | ELF bytes, Rust / CellScript | Stack bytes, Rust / CellScript | Touched bytes, Rust / CellScript |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Logic](LOGIC.md) | 149/149 | 23,703,705 | 16,061,878 | 54,656 / 33,672 | 2,784 / 7,600 | 602,112 / 49,152 |
| [Limit order match](match.json) | 31/31 | 1,611,696 | 1,118,703 | 34,200 / 20,280 | 6,512 / 4,352 | 585,728 / 32,768 |
| [Owned-Owner](pair.json) | 48/48 | 2,921,455 | 2,464,988 | 27,920 / 12,120 | 1,680 / 4,384 | 573,440 / 24,576 |

Logic includes [136 main](logic.json), [11 edge](logic-edges.json) and [two DAO](logic-dao.json) cases. The DAO groups and secondary Type executions are excluded from Logic totals. The 65-output transaction still fails in DAO. The compiler checks both missing-header branches for exit 2. Explicit arithmetic guards preserve the original −1 overflow rejection. The [upstream run](logic-upstream.json) passes all 67 Logic tests in each profile. Both replacement suites retain one release data hash difference out of 268 tests, with two ignored. All 53 Owned-Owner tests pass. The [full pairing comparison](pair-upstream.tsv) still differs on the release hash and the allocator-specific 2,627-key test. The original two older host tests fail in all three Logic configurations.

## Limit Order

The [native entry](../src/match_order.cell) serves as the order Lock and the master Type with the same code identity. It accepts signed relative references at creation and resolves previously created pairs by OutPoint. It checks both mint and melt, including their combination in a single transaction, and matches outstanding orders across unrelated inputs and outputs. Decoding precedes matching. Multiple pairs are visited in the reference key order by rescanning the transaction. This trades quadratic work on large sets for bounded stack use. A single pair takes a direct path after decoding.

The [58 upstream cases](limit-upstream.tsv) run on both the pinned release and the replacement, changing only the limit_order executable. These tests include remote masters, collisions, partial and fulfilled orders and cross-wired assignments. An upstream pass means the original assertions held, including when the reference accepts an unusual assignment. The 31 matched exit codes above cover the fixed pricing corpus. The earlier [single-match study](MATCH_ORDER.md) had fewer transitions and measured 661,707 cycles on those 31 inputs.

The three native programs use fixed serialized widths from their wire types. Logic and Owned-Owner retain the same ELF digests after the source change. Changes to the Limit Order executable also change the settled transaction hashes.

## Signed execution and settlement

The [transfer](signed-logic.json), [withdrawal](signed-withdrawal.json), [Data2 withdrawal](signed-withdrawal-data2.json), [maturity](signed-maturity.json) and [Data2 maturity](signed-maturity-data2.json) receipts bind the programs and the pinned node. Data1 is a separately measured path outside the compiler's VM 2 deployment profile. Both maturity trials include the previous tip, first mature tip and redemption. The [fresh dual-role pair](signed-dual-data2.json) and [repeat](../research/logic-admission/dual/repeat/signed-dual-data2.json) exercise four additional chains. Both SDK modes reconstruct three Logic groups on the first pair and refuse the external-only transfer. Both signed pairs reproduce the six group traces.

[Signed order settlement](signed.json) and its [independent repeat](settlement-variant.json) each measure three groups. Original cycles are 65,843 + 44,039 + 18,699 = 128,581. The two replacement Locks and the same xUDT program use 49,329 + 40,101 + 18,699 = 108,129. [Single and double replacements](replacements.json) preserve the recorded rejection controls. The full deployment and wallet transactions have separate costs.

## Historical matrix

[187 scenarios](differential.json) run distinct scenario programs. All 37 accepts and 150 refusals agree with the pinned reference. **144 numeric exits differ**. This matrix must stay separate from the 228 native comparisons above. The [check](../scripts/check-differential.mjs) compares names, labels and both verdicts with the archived matrix and checks exact exits, cycles and the remaining stable execution fields against a new per-scenario digest. The two run-specific transaction context hashes are excluded. Large unsigned integers retain their exact JSON spelling. The [38 measured groups](public-groups.tsv) bind 37 successful cases. The [historical comparison](history.json) retains the old results independently.

The older Logic and Limit Order models still report seven and two strict proof findings respectively. All three native programs have zero strict findings. These results do not prove complete protocol coverage, including authorization and arbitrary order transitions.

## Reproduce

Use the pinned Rust toolchain, Bash, Git, jq, Node.js 22.18 or later, and the toolchains in the [workflow](../.github/workflows/). Run from the repository root. The pair comparison deliberately returns the full upstream test status, including its two differences.

```bash
./scripts/check.sh
./scripts/history.sh
./scripts/logic-upstream.sh | tee target/logic-replay.log
./scripts/logic-legacy.sh "$(sed -n 's/^Logic evidence directory //p' target/logic-replay.log)"
./scripts/prepare.sh --node
cargo test --locked --manifest-path node/Cargo.toml -- logic::verification::archived logic::verification::altered_evidence --ignored --exact --test-threads=1
research/logic-admission/dual/replay.sh
./scripts/compare-settlement.sh
./scripts/limit-upstream.sh
./scripts/pair-upstream.sh
```

Use the [signed trial instructions](../research/logic-admission/dual/) to create fresh signed transactions. Preserve each new run directory. Recheck the script identities and group measurements before comparing whole transactions.
