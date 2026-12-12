# Signed iCKB deposit and conversion

Each of two fresh local chains committed four transactions. Both issued one receipt against a real genesis DAO deposit, converted it into **97,390,488,752 units**, then transferred those units to a second address. The [recorded transactions](signed-logic.json) used the [original Logic](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/build/release) on one chain and the [default CellScript build](../src/logic.cell) on the other. Genesis DAO and xUDT bytes were identical across the chains.

**The token identities differ.** The original xUDT rejected both attempts to mint under the other Logic identity. A new deployment cannot stand in for the existing issuer in this flow. No mainnet assets, wallets or public RPCs participated.

The native CKB target selects VM 2. Data1 selects VM 1 in this environment. Treat the Data1 trials as path-specific execution evidence outside the compiler deployment contract. The [Data2 trial](#separate-phase-one-withdrawals) also preserves xUDT Data1. The [bundle comparison](../research/logic-admission/) separates execution from role-specific assurance. The [compiler comparison](../research/logic-candidate/) uses a different ELF.

## Reproduce

Use the [node prerequisites](SIGNED_NODE.md) and Rust 1.97.1. The Logic path does not need the DEX reference build. From the repository root, run

```bash
rustup toolchain install 1.95.0 --profile minimal
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./scripts/node-logic.sh
```

Set `CKB_BIN` to reuse a local executable built at the [CKB pin](../node/ckb.rev). The [script](../scripts/node-logic.sh) prepares dependencies, compiles the default Logic ELF, then runs the [signed trial](../node/src/logic.rs) using the [integration spec](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/test/template/specs/integration.toml). The two nodes start in sequence with separate stores, loopback listeners, dummy mining and zero transaction fees. The runner checks CKB 0.207.0 and its short revision. The archived binary SHA-256 was `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. Builds may differ.

The printed directory under `target/logic-node.*` contains a fresh `signed-logic.json` and `checks.log`. The script checks both archived and new receipts and exercises evidence mutations. To recheck all three archived runs after preparation and compilation, use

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

In each additional transaction, input 0 consumes the original deposit under the Logic **Lock**. Input 1 consumes the transferred token Cell under the second holder's secp256k1 signature. The witnesses are an empty byte string at index 0 and a signed WitnessArgs at index 1. The holder burns all 97,390,488,752 units, receives a 1,082 CKB DAO withdrawal request carrying deposit height 53 and recovers 200 CKB in an ordinary Cell. Both outputs use the holder's Lock. No Logic Type executes in this transaction. This is the [prepare step](https://github.com/nervosnetwork/ckb-sdk-rust/blob/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce/src/tx_builder/dao.rs#L152-L183). Maturity and final DAO withdrawal were not exercised.

| Logic mode | Implementation | Deposit Logic Type | Conversion Logic Type | Withdrawal Logic Lock | Withdrawal total |
| --- | --- | ---: | ---: | ---: | ---: |
| Data1 | Original | 85,518 | 75,905 | 87,153 | 1,830,497 |
| Data1 | CellScript | 51,429 | 54,283 | 61,483 | 1,798,803 |
| Data2 | Original | 85,441 | 75,839 | 87,080 | 1,807,823 |
| Data2 | CellScript | 51,415 | 54,262 | 61,459 | 1,791,551 |

The independent replay reports withdrawal costs by Lock input order and then by first appearance of each Type. That gives Logic, secp256k1, DAO and xUDT. The four additional dry-runs on each arm check missing holder signature (−2), burning one unit too few (11), missing deposit header (original 2, CellScript 46) and retaining Logic as the request Lock (6).

The crossed-identity control fails at the first rejecting Type group. The [pinned node](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/types.rs#L657-L659) orders Type groups by Script hash. In the Data2 trial the original Logic receipt spent toward the CellScript token identity fails at the input Logic Type (11). The reverse direction fails at the output xUDT Type (−52). Both Data1 withdrawal arms fail at xUDT (−52). These different first failures are observable when a deployment changes identity.
