# Two signed orders on a local CKB node

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/SIGNED_NODE.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

A buyer and an issuer each signed a joint posting. Their settlement committed on a fresh local chain. The buyer then signed a transfer of the tokens to a third address. The [recorded run](signed.json) covers both original Locks and both replacements. Each side used fresh test accounts. This tests the [single-match path](MATCH_ORDER.md) of the generic Limit Order Lock with a test asset. It does not issue circulating iCKB.

## Reproduction

Install Rust 1.97.1, Clang, LLVM, the [node prerequisites](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea) and the tools from the [README](../README.md). Start at the repository root on Linux x86-64.

```bash
rustup toolchain install nightly-2023-12-04 --profile minimal --target riscv64imac-unknown-none-elf
rustup toolchain install 1.95.0 --profile minimal
./scripts/node.sh
```

The [script](../scripts/node.sh) checks the four [VM comparisons](SETTLEMENT.md) and saved receipts, then builds CKB 0.207.0 at [f7fa443](../node/ckb.rev). To use an existing local executable built at this pin, set `CKB_BIN`. The runner checks its version and short commit and records its SHA-256. The published receipts used `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. Executable hashes can vary by build.

Each run creates an isolated local node under `target/devnet.*` and stops it on exit. The [integration spec](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/test/template/specs/integration.toml) uses dummy mining. The pool accepts zero fees. The runner uses no wallet or public network. Outputs in the printed run directory include signed receipts, the translated input and report, and `settlement.mol`. The report uses `target/settlement` as its artifact root. Keep the root with the run for local inspection. Native [bundle hashes](ISSUE_BUNDLE_PATHS.md) depend on checkout paths.

## Transactions and observations

1. Miner test funds deploy three data-hash programs and fund two independent secp256k1 Locks with 1,000 CKB each. Output 5 supplies an absolute OutPoint that remains live. It is a marker only. No master Type, mint-relative transition, iCKB Logic, DAO deposit or redemption runs.
2. The [posting](../node/src/trade.rs) spends the two funded outputs. Each party signs its own one-input group with the genesis [secp256k1 Lock](https://docs.nervos.org/docs/how-tos/how-to-sign-a-tx). The [original xUDT](https://github.com/nervosnetwork/rfcs/blob/41a469a10cce2104656767944e9aba9a61ab497d/rfcs/0052-extensible-udt/0052-extensible-udt.md) binds the issuer's Lock hash. Only this posting consumes an issuer input. It issues 20,000,000,000 test units to the order and creates the matching Nervina bid.
3. The orders settle 100 CKB against 10,000,000,000 units. This spending path needs no extra signatures. The translated ProtocolBundle binds the actual chain name and genesis, deployment outpoints, live order inputs, token identity, recipient, output data and capacities. The adapter and independent transaction builder must produce identical bytes before submission. The original programs use the independent builder alone.
4. The buyer signs a transfer of the entire payment to a new address. The [runner](../node/src/main.rs) checks transaction hashes, committed witnesses, output bytes, consumption of inputs and continued availability of the successor order and marker.

| Check | Original programs | CellScript Locks with original xUDT |
| --- | ---: | ---: |
| Deployment, posting, settlement, token spend | 4 committed | 4 committed |
| Settlement dry-run cycles | 128581 | 101778 |
| Missing issuer signature | −2 | −2 |
| Missing buyer signature on bid | −2 | −2 |
| One shannon short on Limit Order | 18 | 49 |
| One token unit short on DEX order | 12 | 5 |
| Extra unit without issuer input | −52 | −52 |
| Missing buyer signature on transfer | −2 | −2 |

Each negative case runs only through the node's dry-run RPC and checks the failing group, code hash and error. The first recorded 788-byte settlement matched the corresponding [controlled comparison](replacements.json). The difference in this first trial was 26,803 cycles. Fresh participants and previous outputs can change the measured costs even with identical witnesses. The limited match coverage explains why this result cannot be generalized to an entire protocol or compiler release.

## Two archived deployments

The [first trial](signed.json) and [new trial](settlement-variant.json) used the same three programs on each respective arm and identical fill witnesses. Both have two 16-byte WitnessArgs tables with no fields present. Input outpoints, issuer identities, recipient Locks and the corresponding order and token bindings change. Neither claim below extrapolates from the synthetic transaction.

| Recorded settlement | Limit Order Lock | DEX Lock | xUDT Type | Total cycles |
| --- | ---: | ---: | ---: | ---: |
| First, original | 65,843 | 44,039 | 18,699 | 128,581 |
| New, original | 65,843 | 44,039 | 18,714 | 128,596 |
| First, translated | 39,044 | 44,035 | 18,699 | 101,778 |
| New, translated | 39,044 | 44,035 | 18,699 | 101,778 |

The original arm differs by 15 cycles in the external xUDT group. The individual instruction responsible has not been isolated. The measured difference between arms in the second trial is 26,818 cycles. Neither witness changes nor a new compiler revision explain this observation. The programme's [witness inventory](WITNESS.md) counts the first trial. This second trial is separate.

Run `./scripts/compare-settlement.sh` to reproduce both deployments and the synthetic matrix. The [cost check](../node/src/costs.rs) restores the omitted deployment bytes, inserts the deployment and posted Cells under their actual outpoints, and verifies the recorded settlement transaction on CKB-VM. The three independently measured successful groups must sum exactly to the VM total, which must equal that receipt's node dry-run observation. The test retains all four exact rows and rejects a cost copied between trials. The live driver repeats the check using the new receipt.

The host replay now uses ckb-testtool 1.1.1, ckb-verification and ckb-script 1.1.0 and ckb-vm 0.24.14 in both the public and compiler-review test harnesses. The earlier node driver locks used ckb-script 1.2.1 and ckb-vm 0.24.15 without this verifier. The reference node and its binary pin are unchanged. All other existing locked package versions remain unchanged.

## Verification boundary

Public CI runs `./scripts/compare-settlement.sh`. The [offline tests](../node/src/receipts.rs) restore the redacted code bytes from local binaries, recompute all eight transaction hashes, recover six signer public keys, reconstruct the posting, settlement and transfer, check recorded failure details and re-admit the translated bundle against local artifacts. Swapped posting signatures or a modified fee record fail. The receipts record local node observations. Offline replay cannot independently prove inclusion. Run the live script to obtain fresh node evidence.

The [Developer and Architect review](ASSURANCE.md#replay-a-committed-settlement) covers a separate signed deployment with a different compiler and DEX binary. Its Recipe results are specific to that deployment. The original xUDT remains external in both experiments. No public deployment or production equivalence is claimed.
