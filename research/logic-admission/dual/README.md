# One Logic program in two script roles

The [named artifact](Cell.toml) binds the same parameterless `verify` Action to both CKB roles under [compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a). The [source](../../../src/logic.cell) and the pinned Rust reference are unchanged. The [earlier Data2 control](../withdrawal-data2.json) retains the withdrawal admission failure.

## Results

Two separate local CKB 0.207.0 chains at [the pinned revision](../../../node/ckb.rev) each committed one deployment and four signed business transactions. Both issued 97,390,488,752 units. Each arm also ran 12 rejection controls. The [signed archive](../../../docs/signed-dual-data2.json) and [bundle evidence](evidence.json) distinguish node commitment from offline materialization. The latter covers only the CellScript arm.

| Step | Logic group | Signed bytes | Developer and Architect |
| --- | --- | ---: | --- |
| Deposit | Type output 1 | 640 | Exact match |
| Receipt conversion | Type input 0 | 562 | Exact match |
| Transfer | None | 493 | Zero native artifacts refused |
| Withdrawal request | Lock input 0 | 716 | Exact match |

The 0.40 revalidation preserves the 31,528-byte ELF from [the first dual-role build](https://github.com/CellScript-Labs/CellScript/commit/108a90a279bd722df319b98f60a133286c75fa2d). Only the compiler revision changes in the signed admission ledger. The deployment, both assurance projections, group assignments and original receipt bytes remain fixed.

Both generated SDKs expose a single Action with zero entry bytes. The wallet signs separately. On withdrawal the original empty witness at index 0 and the 85-byte wallet WitnessArgs at index 1 remain in place. The runner checks a stale seal commitment, swapped dependencies, missing required headers, wrong Recipe location and mixed assurance. Both compilations report the same 54 covered ProofPlan records with zero strict issues and the same 14 inferred context reads. This result covers the new Logic source only. The earlier model obligations remain open.

The measured deployment has a new code hash and xUDT issuer. Existing holders cannot treat these units as the earlier issuance. This trial ends at the request. The [separate maturity evidence](../../../docs/SIGNED_LOGIC.md) uses earlier deployments. These results provide no general equivalence or production assurance.

## Group costs

The [six observations](groups.jsonl) come from a replay of the signed groups. The harness restores exact code bytes, checks the selected VM program digest and independently matches group totals to node dry runs. The Code Cell capacity in each deployment uses one CKB per ELF byte plus the same 100 CKB allowance. Stack is entry SP minus minimum SP. Touched guest pages measure cumulative page coverage. They do not measure peak resident memory.

| Logic | ELF bytes | Code Cell CKB | Deposit cycles | Conversion cycles | Request cycles | Stack bytes | Touched page bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 54,656 | 54,756 | 85,441 | 75,839 | 87,080 | 2,784 | 602,112 |
| CellScript | 31,528 | 31,628 | 51,379 | 54,226 | 61,423 | 7,328 | 45,056 |

The [earlier Data2 sample](../../../docs/SIGNED_LOGIC.md) used 31,600 ELF bytes and 51,415, 54,262 and 61,459 Logic cycles. Each new Logic measurement is 36 cycles lower. Deployments, outpoints and wallet signatures differ. The controlled comparison compiles the same source as both a Type-only entry and a shared entry under the same compiler. The two ELFs match byte for byte and the typed contracts have distinct hashes. The observed reduction across compiler revisions cannot be attributed to the role declaration.

## Independent replication

A [second signed pair](repeat/signed-dual-data2.json) uses two more disposable chains, distinct funding outpoints and different wallet keys. Both issued the same number of units as the first pair. The replay verifies signatures, all business transactions, twelve rejection controls per arm and every group cost on each new chain. It matches the six Logic traces by arm, step and new transaction hash, requiring every other measured field to match the first run. SDK materialization and bundle controls use only the first pair.

The complete transaction costs varied across deployments even for the transfer that runs no Logic script. The table shows whole-transaction dry-run cycles. Use the separate group table above to compare Logic execution.

| Transaction | Rust first | Rust repeat | CellScript first | CellScript repeat |
| --- | ---: | ---: | ---: | ---: |
| Deposit | 1,767,268 | 1,806,257 | 1,783,835 | 1,739,785 |
| Conversion | 1,781,877 | 1,797,463 | 1,803,225 | 1,746,874 |
| Transfer | 1,703,728 | 1,711,513 | 1,715,429 | 1,740,808 |
| Request | 1,816,835 | 1,817,873 | 1,777,131 | 1,774,647 |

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
