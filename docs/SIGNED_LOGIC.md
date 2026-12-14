# Signed iCKB deposit and conversion

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/SIGNED_LOGIC.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

See the [dual-role follow-up](../research/logic-admission/dual/) for the new Data2 deployment and signed withdrawal request admitted by both builders. The mature redemptions below use the earlier binaries.

Each of two fresh local chains committed four transactions. Both issued one receipt against a real genesis DAO deposit, converted it into **97,390,488,752 units**, then transferred those units to a second address. The [recorded transactions](signed-logic.json) used the [original Logic](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/build/release) on one chain and the [default CellScript build](../src/logic.cell) on the other. Genesis DAO and xUDT bytes were identical across the chains.

**The token identities differ.** The original xUDT rejected both attempts to mint under the other Logic identity. A new deployment cannot stand in for the existing issuer in this flow. No mainnet assets, wallets or public RPCs participated.

The native CKB target selects VM 2. Data1 selects VM 1 in this environment. Treat the Data1 trials as path-specific execution evidence outside the compiler deployment contract. The [Data2 trial](#separate-phase-one-withdrawals) also preserves xUDT Data1. The [bundle comparison](../research/logic-admission/) separates execution from role-specific assurance. The [compiler comparison](../research/logic-candidate/) uses a different ELF.

## Reproduce

Use the [node prerequisites](SIGNED_NODE.md) and Rust 1.97.1. The Logic path does not need the DEX reference build. From the repository root, run

```bash
rustup toolchain install 1.95.0 --profile minimal
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./scripts/node-logic.sh
```

Set `CKB_BIN` to reuse a local executable built at the [CKB pin](../node/ckb.rev). The [script](../scripts/node-logic.sh) prepares dependencies, compiles the default Logic ELF, then runs the [signed trial](../node/src/logic.rs) using the [integration spec](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/test/template/specs/integration.toml). By default the two nodes start in sequence with separate stores, loopback listeners, dummy mining and zero transaction fees. The runner checks CKB 0.207.0 and its short revision. The archived binary SHA-256 was `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. Builds may differ.

The printed directory under `target/logic-node.*` contains a fresh `signed-logic.json` and `checks.log`. The script checks both archived and new receipts and exercises evidence mutations. To recheck all five archived runs after preparation and compilation, use

```bash
cargo test --locked --manifest-path node/Cargo.toml logic::verification::archived -- --ignored --exact --nocapture
```

## What the node executed

1. The same funding target on both chains aligns the deposit height. Miner outputs fund code Cells for Logic and original xUDT, a 1,282 CKB wallet Cell and change. Only the setup uses the integration miner's always-success Lock. The program Cells carry 100 CKB of capacity beyond the byte count of each ELF.
2. The wallet spends the funded Cell into a 1,082 CKB DAO deposit locked by Logic and a 200 CKB receipt under the wallet Lock with Logic as its Type. DAO occupied capacity is 82 CKB, leaving 1,000 CKB of principal. The DAO Type resolves via the Type ID of genesis transaction 0, output 2. Its program bytes match the archived DAO exactly. The receipt encodes quantity 1 and 100,000,000,000 shannons in little-endian `u32` and `u64`.
3. The wallet spends only the receipt. The mint transaction names the deposit block in its header dependencies. Both deposits committed at height 53 with accumulated rate 10,267,943,130,873,150. Integer division of `100000000000 × 10^16` by that rate gives the 16-byte little-endian xUDT amount. This deposit is below the oversize fee threshold. The DAO deposit remains live.
4. The wallet transfers the entire amount to a fresh secp256k1 Lock. This transaction has no Logic dependency. Each of the three wallet spends has one input and one ordinary secp256k1 WitnessArgs signature. Logic reads transaction state and needs no custom witness. The ephemeral private keys are never saved.

The [shared runner](../node/src/main.rs) calls the local dry-run RPC before ordinary `send_transaction`, checks the committed transaction hash and witnesses, and verifies the spent inputs and live outputs. The [offline tests](../node/src/logic_receipts.rs) reconstruct genesis and resolve the signed transactions in CKB-VM. They rebuild the deployment from pinned ELF files, verify each recorded block's transaction and witness commitment using its companion cellbase, recover signatures and rerun both valid and invalid wallet transactions. These receipts do not contain the intervening blocks or replay miner funding. They provide evidence for the recorded cases only.

## Measurements

| Step | Original groups | Original total | CellScript groups | CellScript total |
| --- | --- | ---: | --- | ---: |
| Deposit, in order of secp256k1, DAO, Logic | 1,710,988 + 9,995 + 85,518 | 1,806,501 | 1,697,987 + 9,995 + 51,429 | 1,759,411 |
| Mint, in order of secp256k1, Logic, xUDT | 1,716,793 + 75,905 + 13,425 | 1,806,123 | 1,729,262 + 54,283 + 13,425 | 1,796,970 |
| Transfer, in order of secp256k1, xUDT | 1,692,565 + 18,085 | 1,710,650 | 1,724,306 + 18,085 | 1,742,391 |

The offline group sums match the node's dry-run cycles. Keys, signatures and input outpoints differ. The final transfer illustrates how signature variation affects the total even when both arms run only the original secp256k1 and xUDT programs. For this recorded pair, Logic alone used 34,089 fewer cycles at deposit and 21,622 fewer at conversion. Its ELF was 31,600 bytes versus 54,656 bytes, reducing deployed capacity by 23,056 CKB under identical padding.

| Dry-run control per chain | Original exit | CellScript exit |
| --- | ---: | ---: |
| Missing signature, separately for deposit, conversion and transfer | −2 | −2 |
| Claim two receipt units against one deposit | 10 | 10 |
| Omit the deposit header dependency | 2 | 46 |
| Mint one extra unit | 11 | 11 |
| Mint against the other Logic identity | −52 | −52 |
| Add one unit during transfer | −52 | −52 |

All 16 controls were rejected. Each changed raw transaction was signed again before dry-run. No rejected transaction was submitted. The missing header reproduces the [observed failure-code difference](LOGIC.md). The original xUDT checks the full Logic Script hash followed by `00000080` in its args. The crossed attempts failed at the output xUDT Type on both chains. The local `data1` identities are specific to these binaries and do not represent a migration of deployed positions. This default trial stops after the transfer. The following separate runs exercise the deposit Lock.

## Separate phase-one withdrawals

Two more experiments repeat the entire sequence with new keys and chains and append a fifth transaction. Run either command from the same prepared repository.

```bash
./scripts/node-logic.sh --withdrawal
./scripts/node-logic.sh --withdrawal-data2
```

The first experiment uses [Logic Data1](signed-withdrawal.json). The second uses [Logic Data2](signed-withdrawal-data2.json) for both implementations. xUDT remains Data1, secp256k1 remains Data and DAO remains Type. Changing Logic's hash type changes the Script hash and the token owner even for identical program bytes. Each experiment committed 10 transactions and rejected 24 control transactions in dry-run.

In each additional transaction, input 0 consumes the original deposit under the Logic **Lock**. Input 1 consumes the transferred token Cell under the second holder's secp256k1 signature. The witnesses are an empty byte string at index 0 and a signed WitnessArgs at index 1. The holder burns all 97,390,488,752 units, receives a 1,082 CKB DAO withdrawal request carrying deposit height 53 and recovers 200 CKB in an ordinary Cell. Both outputs use the holder's Lock. No Logic Type executes in this transaction. This is the [prepare step](https://github.com/nervosnetwork/ckb-sdk-rust/blob/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce/src/tx_builder/dao.rs#L152-L183). These two trials stop at preparation. The [full maturity trial](#full-dao-maturity-on-the-original-integration-spec) continues through final withdrawal.

| Logic mode | Implementation | Deposit Logic Type | Conversion Logic Type | Withdrawal Logic Lock | Withdrawal total |
| --- | --- | ---: | ---: | ---: | ---: |
| Data1 | Original | 85,518 | 75,905 | 87,153 | 1,830,497 |
| Data1 | CellScript | 51,429 | 54,283 | 61,483 | 1,798,803 |
| Data2 | Original | 85,441 | 75,839 | 87,080 | 1,807,823 |
| Data2 | CellScript | 51,415 | 54,262 | 61,459 | 1,791,551 |

The independent replay reports withdrawal costs by Lock input order and then by first appearance of each Type. That gives Logic, secp256k1, DAO and xUDT. The four additional dry-runs on each arm check missing holder signature (−2), burning one unit too few (11), missing deposit header (original 2, CellScript 46) and retaining Logic as the request Lock (6).

The crossed-identity control fails at the first rejecting Type group. The [pinned node](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L657-L659) orders Type groups by Script hash. In the Data2 trial the original Logic receipt spent toward the CellScript token identity fails at the input Logic Type (11). The reverse direction fails at the output xUDT Type (−52). Both Data1 withdrawal arms fail at xUDT (−52). These different first failures are observable when a deployment changes identity.

## Full DAO maturity on the original integration spec

The [separate maturity trial](signed-maturity.json) repeats both Data1 deployments, deposits, conversions, transfers and preparation transactions from fresh keys. In the last transaction the token holder spends the DAO request and receives principal plus interest in an ordinary Cell. This transaction executes only the genesis secp256k1 Lock and DAO Type. The preceding preparation step executes the original or translated Logic Lock. This experiment retains the Data1 scope limitation described above.

```bash
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./scripts/node-logic.sh --maturity
```

This option starts two separate nodes concurrently. The [runner](../node/src/logic_maturity.rs) uses the unchanged genesis, epoch parameters and DAO binary. The pinned node's [generate_epochs implementation](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/rpc/src/module/test.rs#L671-L696) obtains, processes and commits each block template. Single-block generation at the boundary captures the two adjacent headers surrounding the required epoch fraction. This recorded pair took about 14 minutes and used about 2.5 GiB for the two node stores together. The two trial processes ran in parallel and their receipts were combined after checking their CKB and network identities. The runner now starts the two chains in separate threads.

The deposit at height 53 had epoch 0 + 53/1,000. The request at height 62 fell in that same epoch. The [minimum unlock point](https://github.com/nervosnetwork/ckb-sdk-rust/blob/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce/src/util.rs#L98-L120) was epoch 180 + 53/1,000. Both runs kept the original fractional position in the absolute epoch `since`. The first qualifying tip reached height 321,196 (epoch 180 + 96/1,800) and both redemptions committed at height 321,199.

Both signed transactions passed the node's Script-only dry-run before maturity. The pool's `test_tx_pool_accept` rejected the same bytes with `Immature(Inputs[0])` at the request tip. Once the chain reached the required epoch, the pool check passed. Ordinary submission and the live output check followed. No rejected transaction was sent to the pool.

The request occupies 102 CKB, including the new 20-byte Lock args. The deposit occupied 82 CKB. The runner checks the [withdrawal calculation](https://github.com/nervosnetwork/ckb-sdk-rust/blob/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce/src/tx_builder/dao.rs#L349-L365) against `calculate_dao_maximum_withdraw` using the two real outpoints. With deposit rate 10,267,943,130,873,150 and preparation rate 10,311,334,388,787,869, each zero-fee output contains 108,614,137,789 shannons, including 414,137,789 shannons of interest.

The final transaction uses a single WitnessArgs slot. Its `lock` field holds the 65-byte signature and its `input_type` field selects the deposit header at index 0 with an eight-byte little-endian integer. Signing replaces only `lock` with the placeholder. In both offline replays changing the header index to 1 after signing preserves the raw transaction hash and causes the secp256k1 Lock to reject.

The [receipt checks](../node/src/logic_receipts.rs) validate both boundary header hashes and their parent link, compare epoch fractions, reconstruct the exact committed transaction and reproduce the Script costs. Checkpoints provide progress observations. The archive does not include every intervening header. Reproducing the node's contextual admission checks requires a fresh maturity run.

| Final spend | Original Logic chain | CellScript Logic chain |
| --- | ---: | ---: |
| secp256k1 cycles | 1,705,180 | 1,696,610 |
| DAO cycles | 11,978 | 11,978 |
| Total cycles | 1,717,158 | 1,708,588 |
| Zero signature placeholder | −11 | −11 |

The two runs committed all twelve transactions. Each arm rejected the twelve earlier controls, the zero signature placeholder in the final Script dry-run and the valid early spend in the pool check. The post-signing header-index mutation was a separate offline test. All variation in final Script costs came from the secp256k1 group.

## Full maturity with Data2 Logic

The [Data2 archive](signed-maturity-data2.json) records two additional independent chains and twelve commitments. Both deployments use Logic Data2, xUDT Data1 and the original genesis DAO and secp256k1 scripts. Each deployed Logic identity determines its own xUDT args. Both token amounts are 97,390,488,752 units. This run tests new deployments with new keys.

```bash
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./scripts/node-logic.sh --maturity-data2
```

Both deposits committed at height 53 and the withdrawal requests at 62. The same sealed spend that failed the early pool check reached the first mature tip at 321,196 and committed at 321,199. Each payout is **108,614,137,789 shannons**, with 414,137,789 shannons of interest and zero fee. The replay verifies the amount on each chain and requires both totals to match. Substituting the previous tip for the first mature header or modifying one maximum fails the archive tests.

| Selected group or total | Rust chain cycles | CellScript chain cycles |
| --- | ---: | ---: |
| Receipt conversion, Logic Type | 75,839 | 54,262 |
| Withdrawal request, Logic Lock | 87,080 | 61,459 |
| All groups in the withdrawal request | 1,819,032 | 1,784,976 |
| Redemption, original secp256k1 | 1,679,416 | 1,697,131 |
| Redemption, original DAO | 11,978 | 11,978 |
| All groups in the redemption | 1,691,394 | 1,709,109 |

Each chain rejected the twelve pre-redemption controls and the zero signature placeholder (−11). Both also rejected the premature spend at the pool after successful Script execution. Offline replay checks the signed header index in the shared WitnessArgs and separately checks the block commitment. The final spend contains no Logic group. Its cycle difference is entirely in signature verification. The preceding Logic Lock is still outside the Type-only [bundle assurance](../research/logic-admission/).
