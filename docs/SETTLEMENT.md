# Settling two orders with a ProtocolBundle

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/SETTLEMENT.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

This experiment matches the [iCKB Limit Order Lock](MATCH_ORDER.md) against the independent [Nervina DEX order Lock](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/749ec034de136d75aa6e2eddb1cca2edf24408ca). An actual xUDT Type from the pinned iCKB distribution checks token conservation. The asset identity is synthetic. This exercises the generic Limit Order protocol and makes no assertion about circulating iCKB.

## The trade

Both inputs hold 1,000 CKB. The first is an existing action-1 order with a master OutPoint. It holds 20,000,000,000 base units of the test asset. It offers units for shannons at 1 to 1. The other order offers CKB for 10,000,000,000 units with a fixed recipient and token Type hash.

| Slot | Settlement output | Capacity | Token units |
| --- | --- | ---: | ---: |
| 0 | Same Limit Order Lock and master | 1,100 CKB | 10,000,000,000 |
| 1 | Recipient specified by the DEX order | 900 CKB | 10,000,000,000 |

The 89-byte order and 16-byte payment share the same token Type. The recipient is a synthetic output Script. There is no recipient input that could activate cancellation. The deployment is local to ckb-testtool. Neither Lock requires a signature for this path. No fees, change, mainnet identity, live-input proof or future recipient spend is modeled.

## Evidence stages

1. [Preparation](../scripts/prepare.sh) pins both repositories and CKB SDK v5.1.0. The [test](../tests/settlement.rs) reconstructs two independent package roots from their source files and [locked manifests](../composition). Each participant records the SHA-256 of its exact Cell.lock as its local root node identity. These are experiment coordinates. The test checks unchanged lock bytes, strict ProofPlan and independently checked artifact files. Both deploy by Data2.
2. The public compiler checks the two Lock artifacts, network, dependency positions, four exclusive roles, respective Lock and Type identities, capacities and data commitments. Both metadata transaction checks pass. Duplicate exclusive input ownership and inconsistent capacity produce PB200 and PB206. The adapter rejects the conflict report and a modified resolved output.
3. The pinned CKB adapter materializes the successful report as one **788-byte** transaction. The offline report retains `not-executed` for both VM and chain evidence. The harness executes those exact bytes in a separate CKB-VM step. The xUDT ELF is an external dependency. Its SHA-256 is `e9b92e5783f692f6ee99ca20eeda5f3da282e0f4010eb4fbd3db4e3058239349`. It has no CellScript proof record.
4. [Recorded evidence](settlement.json) checks the raw and serialized transaction identities, materialization evidence and each VM's measured cycles, memory, digest and exit. The whole successful transaction costs exactly the sum of its three measured groups. Separate VM controls reduce the CKB delivery by one shannon, reduce the token payment by one base unit while preserving total supply, or create one extra unit. Only the Limit Order, DEX and xUDT groups respectively reject. These controls are separate transactions.

## Four replacement combinations

The [comparison](replacements.json) runs the same trade and all three controls with both originals, each single replacement and both replacements. Only the all-CellScript Lock combination is admitted as a two-participant ProtocolBundle. The other rows are independent VM experiments. The DEX binary is rebuilt using the pinned project's [reference procedure](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/749ec034de136d75aa6e2eddb1cca2edf24408ca/scripts/reference.sh). The release Limit Order binary is identical for the two iCKB pins. Every row checks the actual program hashes. The transaction shape, quantities and token dependency stay fixed. Code dependencies, Lock identities and transaction hashes follow the chosen binaries.

| Limit Order | DEX | Limit cycles | DEX cycles | xUDT cycles | Transaction cycles |
| --- | --- | ---: | ---: | ---: | ---: |
| Rust | Rust | 65843 | 44039 | 18699 | 128581 |
| CellScript | Rust | 39044 | 44039 | 18699 | 101782 |
| Rust | CellScript | 65843 | 44035 | 18699 | 128577 |
| CellScript | CellScript | 39044 | 44035 | 18699 | 101778 |

All four combinations accept settlement and reject all three controls. The two replacements save 26,803 cycles on this transaction. The Limit Order subset accounts for 26,799. This cannot establish a general speedup across different paths or an improvement since compiler 0.17.

## Reproduction

Run `./scripts/check.sh` for the checked bundle and three-group replay. It writes `target/settlement/input.json`, `report.json`, `tx.mol` and `evidence.json` under that directory. Run the following with Clang and LLVM available for the four combinations. The additional run also executes the 13 upstream DEX tests.

```bash
rustup toolchain install nightly-2023-12-04 --profile minimal --target riscv64imac-unknown-none-elf
./scripts/compare-settlement.sh
```

The output is `target/settlement/replacements.json`. Tests use the pinned compiler, SDK, Rust and Cargo dependencies, with a 100 million cycle ceiling. Review the reported hashes before changing any reference. See the [separate Recipe and assurance review](ASSURANCE.md) for the later compiler. The [local node replay](SIGNED_NODE.md) uses signed posting and payment transfer with a separate deployment. Full protocol migration remains open.

The native bundle hash incorporates absolute source paths. [Cross-directory findings](ISSUE_BUNDLE_PATHS.md) explain the difference between the complete local evidence and the tracked portable snapshot. The runner also writes `target/settlement/portable.json`.
