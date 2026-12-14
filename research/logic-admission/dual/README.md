# One Logic program in two script roles

The [named artifact](Cell.toml) binds the same parameterless `verify` Action to both CKB roles under [compiler 43aa64ee](https://github.com/CellScript-Labs/CellScript/commit/43aa64eeb9edc2f0a9a4cc054c4c3f683c273934). The [source](../../../src/logic.cell) now handles missing headers and arithmetic rejection explicitly. The [earlier Type-only control](../withdrawal-data2.json) retains the withdrawal admission failure.

## Results

Two separate local CKB 0.207.0 chains at [the pinned revision](../../../node/ckb.rev) each committed one deployment and four signed business transactions. Both issued 97,390,488,752 units. Each arm also ran 12 rejection controls. The [signed archive](../../../docs/signed-dual-data2.json) and [bundle evidence](evidence.json) distinguish node commitment from offline materialization. The latter covers only the CellScript arm.

| Step | Logic group | Signed bytes | Developer and Architect |
| --- | --- | ---: | --- |
| Deposit | Type output 1 | 640 | Exact match |
| Receipt conversion | Type input 0 | 562 | Exact match |
| Transfer | None | 493 | Zero native artifacts refused |
| Withdrawal request | Lock input 0 | 716 | Exact match |

The two independent builds reproduce the current 33,672-byte Logic ELF. The named artifact and Type-only control have distinct typed contracts. The [plain package lock](plain.lock) records the control built from the same source. The two missing-header checks retain exit 2 in both roles.

Both generated SDKs expose a single Action with zero entry bytes. The wallet signs separately. On withdrawal the original empty witness at index 0 and the 85-byte wallet WitnessArgs at index 1 remain in place. The runner checks a stale seal commitment, swapped dependencies, missing required headers, wrong Recipe location and mixed assurance. Both compilations report the same 54 covered ProofPlan records with zero strict issues and the same 14 inferred context reads. This result covers the new Logic source only. The earlier model obligations remain open.

The measured deployment has a new code hash and xUDT issuer. Existing holders cannot treat these units as the earlier issuance. This trial ends at the request. The [separate maturity evidence](../../../docs/SIGNED_LOGIC.md) uses separate deployments. These results provide no general equivalence or production assurance.

## Group costs

The [six observations](groups.jsonl) come from a replay of the signed groups. The harness restores exact code bytes, checks the selected VM program digest and independently matches group totals to node dry runs. The Code Cell capacity in each deployment uses one CKB per ELF byte plus the same 100 CKB allowance. Stack is entry SP minus minimum SP. Touched guest pages measure cumulative page coverage. They do not measure peak resident memory.

| Logic | ELF bytes | Code Cell CKB | Deposit cycles | Conversion cycles | Request cycles | Stack bytes | Touched page bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 54,656 | 54,756 | 85,441 | 75,839 | 87,080 | 2,784 | 602,112 |
| CellScript | 33,672 | 33,772 | 44,170 | 52,033 | 54,361 | 7,600 | 49,152 |

The [previous measurements](https://github.com/CellScript-Labs/cellscript-ickb/tree/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/research/logic-admission/dual) used 31,528 ELF bytes and 51,379, 54,226 and 61,423 group cycles. Source, compiler, deployments, outpoints and wallet signatures changed together. The lower costs cannot be attributed to the role declaration.

## Independent replication

A [second signed pair](repeat/signed-dual-data2.json) uses two more disposable chains, distinct funding outpoints and different wallet keys. Both issued the same number of units as the first pair. The replay verifies signatures, all business transactions, twelve rejection controls per arm and every group cost on each new chain. It matches the six Logic traces by arm, step and new transaction hash, requiring every other measured field to match the first run. SDK materialization and bundle controls use only the first pair.

The complete transaction costs varied across deployments even for the transfer that runs no Logic script. The table shows whole-transaction dry-run cycles. Use the separate group table above to compare Logic execution.

| Transaction | Rust first | Rust repeat | CellScript first | CellScript repeat |
| --- | ---: | ---: | ---: | ---: |
| Deposit | 1,827,784 | 1,818,552 | 1,764,726 | 1,747,004 |
| Conversion | 1,812,579 | 1,806,133 | 1,801,888 | 1,780,859 |
| Transfer | 1,711,004 | 1,734,330 | 1,727,706 | 1,715,543 |
| Request | 1,804,726 | 1,826,694 | 1,763,578 | 1,773,943 |

## Repeat from the repository root

Use Linux, the pinned Rust 1.97.1 and Node.js 22.18 or later. The [runner](replay.sh) fetches locked inputs, archives the two Git revisions of the compiler and SDK into an isolated build, builds the ELF and both SDKs, compares the ledger and group records byte for byte, and [checks the generated interfaces](check.mjs). An optional first argument selects a local Git repository containing the pinned compiler commit. The historical runner keeps its own dependency tree. The offline VM harness still uses the repository's original compiler support library.

```bash
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
research/logic-admission/dual/replay.sh
```

To repeat the node trial after the replay, provide an executable built at the pinned CKB revision. The two temporary chains use independent keys and outpoints. Check the new receipt in its own directory and keep the archived comparison intact.

```bash
export CKB_BIN=/absolute/path/to/ckb
export RUN_DIR="$(mktemp -d "$PWD/target/dual-fresh.XXXXXXXX")"
cargo run --locked --manifest-path node/Cargo.toml -- --logic-dual-data2
export LOGIC_RECEIPT="$RUN_DIR/signed-dual-data2.json"
cargo test --locked --manifest-path node/Cargo.toml logic::verification::fresh -- --ignored --exact --nocapture
```
