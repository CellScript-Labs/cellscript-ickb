# Local signing on authoring v16

The [Logic receipt](signed-logic.json) covers deployment, deposit,
conversion of a receipt into xUDT and transfer on each arm. The
temporary driver selects the reviewed Logic digest. It still checks
the upstream Logic, xUDT and DAO binaries. This exercise excludes
redemption, withdrawals and limit-order settlement.

### Historical comparison

For the compiler's separate 187-row suite, use a clean checkout with
its benchmark submodule initialized, the sibling CKB SDK checkout at
the required pin and the compiler toolchain. Set `CELLSCRIPT_SOURCE`
to the absolute path of that checkout and run
`research/authoring-v16/signed/check-matrix.sh`. The helper uses the
[existing independent check](../../candidate/check.mjs) and the new
compiler revision. It verifies the runner, inputs, candidate, all
stable rows and four individual group observations.

All 37 accepts and 150 rejections agree with the reference verdicts.
After excluding only the randomized transaction context digests, the
stable rows match the [earlier candidate](../../candidate). The ordinary
comparison against `9120a799` still has 173 mismatches. Ten successful
measurements decreased by 36 cycles. For the two wrong-xUDT-args
transactions the first reported errors switch between 48 and -52.
See [the group order study](../../receipt-order). The original matrix
remains unchanged. The candidate retains `NOT_PROVEN` and
`production_equivalence_claim = false`.

The [receipt](signed-logic.json) covers 8 unique committed transaction hashes
and 16 matched rejections. Counts include deployment and setup
transactions recorded with a committed status. Each file is counted
separately. Only explicit rejection records with a matching expectation
are included.

## Reproduction

Use a full clone with the [source revision](source.rev) available.
Build `cellc` at [this compiler revision](compiler.rev) in a separate
CellScript checkout. The pinned repository dependencies supply the Rust test harness.
The program under test is compiled with the separate compiler.

Use Node 22.18 or later and install the reference build prerequisites
from the repository README. Run from the repository root.

```sh
./scripts/prepare.sh --node

export CELLC=/absolute/path/to/cellc
research/authoring-v16/signed/replay.sh
```

The default mode checks the [receipt hashes](receipts.sha256), rebuilds
the programs, requires independent artifact verification and checks the
[program digests](programs.sha256) in a disposable source tree.
The Logic trial uses the benchmark submodule at the pinned revision.

To run a new trial, build CKB at [the node pin](../../../node/ckb.rev)
using the [local driver](../../../scripts/node-logic.sh) as a reference.
Set `CKB_BIN` to the binary's absolute path and append `--fresh` to the
replay command. It starts an isolated integration chain and checks
the new receipts. The script prints the output directory. Fresh keys,
contracts and transaction hashes may differ.

The archived node was CKB 0.207.0 at `f7fa44367`. The trial covers the
listed paths. Protocol equivalence, a complete SDK migration and
production deployment remain open.
