# Missing deposit headers in both Logic roles

Receipt conversion executes the Logic Type script. A withdrawal request
executes the same program as a Lock. On both paths the original Rust Logic
reports exit 2 if the input's committed header is missing. The earlier
[CellScript source](../authoring-v16/source/src/logic.cell) exited with 46
inside the DAO rate reader before the application could select an error.

[The revised source](logic.cell) adds a single error declaration and two
guards. The checks for deposit shape and receipt encoding keep their order.
Immediately before each rate read the application checks for a header.

```cellscript
require ckb::input_has_header(cell) else HeaderError::Missing;
let rate = dao::input_accumulated_rate(cell);
```

Only a missing item produces false. An invalid source, failed read or
unexpected header width still terminates with a compiler runtime error.
The rate reader keeps its own checks. This choice adds one successful
header probe on each of the two paths.

## Evidence

[First pair](first/signed-dual-data2.json) and [second pair](repeat/signed-dual-data2.json)
use distinct wallet keys and transactions on four disposable local CKB
chains. Each pair deploys the original Logic and the revised translation
separately. Each chain commits a deposit, receipt conversion, token
transfer and withdrawal request. Across 16 business transactions and
48 rejection controls, eight missing-header cases return 2 in the
expected group. The two deployments have different script identities.
The token owner argument and signatures are bound to each deployment.

Both [first](first/evidence.json) and [repeat](repeat/evidence.json)
reviews reconstruct the 640, 562 and 716 signed bytes for the three
Logic steps in Developer and Architect modes. The 493-byte transfer
only executes external scripts. Both modes refuse to claim native
coverage for that step. All 58 ProofPlan records have on-chain coverage,
including two checked failure mappings. The 14 context reads agree
with the earlier [dual SDK review](../dual-sdk/).

### Costs per Logic group

The [control](first/control.jsonl) recompiles the earlier source with
the same [compiler](compiler.rev) and replays the [archived transactions](../logic-admission/pc-relative/).
The [new run](first/node.jsonl) uses fresh transactions and the revised
source. The measurements below repeat in the second pair. Cycles refer
to one group, excluding other groups and node overhead.

| Operation | Rust cycles | Earlier cycles | Revised cycles | Change | Earlier → revised instructions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Deposit | 85,441 | 51,367 | 51,435 | +68 | 13,277 → 13,277 |
| Convert receipts | 75,839 | 54,226 | 54,855 | +629 | 19,001 → 19,037 |
| Request withdrawal | 87,080 | 61,423 | 62,052 | +629 | 20,256 → 20,292 |
| Convert without header | 74,095 | 44,729 | 44,790 | +61 | 12,310 → 12,306 |
| Request without header | 81,928 | 46,002 | 46,063 | +61 | 11,946 → 11,942 |

| Measure | Rust | Earlier | Revised |
| --- | ---: | ---: | ---: |
| ELF bytes | 54,656 | 31,528 | 31,800 |
| Observed stack bytes | 2,784 | 7,328 | 7,344 |
| Guest page bytes touched | 602,112 | 45,056 | 45,056 |
| Code Cell allocation in this harness, CKB | 54,756 | 31,628 | 31,900 |

The harness adds 100 CKB to the ELF byte count. This allocation is
specific to the fixture. Page totals describe touched guest pages.
The deposit uses no header syscall. A successful conversion or request
goes from one header load to two. A missing header still takes one.

### Which group rejected the transaction

For the wrong-owner conversion, [the trace helper](groups.rs) executes
each refusing Type group on the same signed transaction and compares
the first failure with the whole-transaction result. Logic returns 11
and xUDT returns −52 in both deployments. The ordering by script hash
places Logic first on the original deployment and xUDT first on the
revised deployment. This differs from the separate [receipt-only benchmark](../receipt-order/),
which uses a reduced program. That benchmark keeps its own reference.

These trials stop at the withdrawal request. They leave arithmetic
overflow diagnostics, general equivalence and production deployment open.

## Reproduction

Use Rust 1.97.1, Node 22.18 or later, Git, patch, tar and sha256sum.
Build `cellc` at [compiler.rev](compiler.rev) in a CellScript clone.
From this repository root run

```sh
export CELLC=/absolute/path/to/cellc
research/input-headers/replay.sh /path/to/CellScript --saved
export CKB_BIN=/absolute/path/to/ckb
research/input-headers/replay.sh /path/to/CellScript --fresh
```

Both commands prepare the [pinned dependencies](../../scripts/prepare.sh),
extract [source.rev](source.rev) into isolated directories and check
the [control](control.sha256) and [revised](node.sha256) ELF digests.
The patches instrument the temporary node driver and set its expected
ELF and exit codes. The saved run checks the [eight files](receipts.sha256),
verifies the transactions and compares regenerated traces and SDK evidence
byte for byte. It needs no running node. Dependency preparation may
use the network. The fresh run starts local CKB 0.207.0 nodes built at
[the pinned revision](../../node/ckb.rev) and writes a new pair under
`target/header-receipts.*`. Its wallet keys and transaction hashes vary.
