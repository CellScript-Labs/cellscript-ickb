# Limit Order migration to a native Lock

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/MATCH_ORDER.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

## What changed

The [historical model](../src/limit_order.cell) uses two Type actions with witness-supplied amounts. The [historical probes](../tests/ickb_diff/order_and_owner_programs.rs) use low limbs, fixed prices and a fixed match threshold. We keep both for regression checks. The new [Lock](../src/match_order.cell) implements one path of the [original entry](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/limit_order/src/entry.rs) in 74 nonblank lines excluding full-line comments.

The path consumes one order with action 1 and produces one successor with action 1 and the same absolute master OutPoint. It scans for the output by full Lock hash. The input and output must have identical UDT Type hashes. The script must have empty args. The transaction may include unrelated inputs and outputs. A master using the same identity as a Type, additional grouped orders, mint-relative references, minting and melting are outside the supported subset and rejected. This subset cannot replace the upstream binary.

Both sides read actual 89-byte order data. The first 16 bytes encode the little-endian UDT amount. The remaining bytes carry a four-byte action, 36-byte master OutPoint, two pairs of u64 multipliers and a one-byte minimum exponent. No entry witness supplies balances or prices. The successor must preserve all 73 bytes after the amount.

The Lock compares the products of direction multipliers in u128. Both weighted value and partial UDT sale checks use `c256::require_sum2_products_lte`. Each weighted amount fits in 192 bits and the two-term sum fits in 193 bits. The exponent is bounded at 64. A full CKB fill reaches occupied capacity. A full UDT sale leaves zero units. Both exceptions are tested.

## Reproduction

Run `./scripts/check.sh`. For the [original revisions](../scripts/upstream.sh) also run `./scripts/upstream.sh` as described in the README. The [test](../tests/match_order.rs) checks the actual reference ELF SHA-256 `baf689bea596f8206d8c80e914ef36f828c9f95dad72049d2595c824df90da3a`. It is byte-identical at f7bbf7fe and 567e95c9. No patching is used. The 31 cases stay separate from the historical 187 and the arithmetic probes.

Rust 1.97.1, CellScript 1f465296, ckb-testtool 1.1.1 and ckb-vm 0.24.14 run deterministic resolved transactions with a 100 million cycle ceiling. The Type script is an always-success fixture, so token conservation is outside the test. The harness compares whole-transaction Script verdicts, independently measures each Lock group and checks each program digest, serialized data and transaction length. The new Lock changes Script identity. The cases omit node balance checks, deployment, signing and indexer migration.

## Observations

All [31 pairs](match.json) agree on verdict. Eleven accept, including both directions, a shifted output, full fills and maximal multipliers. Twenty reject, including insufficient value, a partial fill one unit short at u128::MAX, mismatched identities and invalid layouts. Exit numbers differ. The test checks them separately.

| Lock | ELF bytes | Code Cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Full Rust release | 34200 | 34261 | 661592 | 950104 | 6512 | 585728 |
| CellScript match subset | 9752 | 9813 | 370847 | 514503 | 4256 | 24576 |

Code Cells assume a 20-byte Lock argument with no Type and no fees. Memory reports stack displacement after argument setup and distinct touched 4 KiB guest pages. The reductions reflect different program coverage and these fixtures. They do not measure a compiler version change.

The standalone checker accepts the Lock. All 21 ProofPlan records have status `ckb-runtime` with zero strict findings. The [pinned EffectFacts](match-effects.json) contain 14 context reads, including both sides' occupied capacities, and no lifecycle or process operations. The test checks these facts at the public pin. There is no proof of the UDT Type's internal semantics. The two historical Type-action conservation findings and seven Logic findings remain open. No ProtocolBundle, Recipe or deployment equivalence is claimed.
