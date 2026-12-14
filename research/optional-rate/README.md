# One creation header read for iCKB Logic

[A single binding](logic.cell) supplies the rate for both receipt conversion
and withdrawal. In each path it replaces the presence probe and rate read
in the [guarded version](../input-headers/logic.cell).

```cellscript
require let Option::Some(rate) = dao::try_input_accumulated_rate(cell) else HeaderError::Missing;
```

The input selects the creation header. A missing header gives exit 2.
A zero rate is a present value. A terminal reader error keeps its own
code. The two uses in Logic each produce a checked failure record.
Both assurance modes report 56 ProofPlan records, two header read sites
and the same EffectFacts digest as the guarded version. The source is
specific to this experiment. The root package keeps its own pin.

## Results

The [first](first/signed-dual-data2.json) and [repeat](repeat/signed-dual-data2.json)
pairs each use two independent node chains, one running the original Rust
code and one running the translated Logic under Data2. Each deployment
commits a deposit, a receipt conversion, a token transfer and a withdrawal
request and rejects 12 control transactions. Across the pairs this gives
16 committed steps and 48 rejections. Each pair uses different signing
keys and transaction hashes. The group measurements repeat exactly.

The [first trace](first/node.jsonl) and [repeat trace](repeat/node.jsonl)
measure individual CKB-VM script groups. The guarded column uses the
[saved control](../input-headers/first/node.jsonl) after rebuilding its
ELF with the same compiler and verifying its digest. Other groups and
node overhead are excluded.

| Logic operation | Rust cycles | Guarded cycles | Single read cycles | Change from guarded | Instructions, guarded → single read |
| --- | ---: | ---: | ---: | ---: | ---: |
| Deposit | 85,441 | 51,435 | 51,455 | +20 | 13,277 → 13,277 |
| Convert | 75,839 | 54,855 | 54,387 | −468 | 19,037 → 19,048 |
| Request withdrawal | 87,080 | 62,052 | 61,580 | −472 | 20,292 → 20,299 |
| Convert without a header | 74,095 | 44,790 | 44,836 | +46 | 12,306 → 12,326 |
| Request without a header | 81,928 | 46,063 | 46,105 | +42 | 11,942 → 11,958 |

| Measure | Rust | Guarded | Single read |
| --- | ---: | ---: | ---: |
| ELF bytes | 54,656 | 31,800 | 31,880 |
| Observed stack bytes | 2,784 | 7,344 | 7,408 |
| Guest page bytes touched | 602,112 | 45,056 | 45,056 |
| Code Cell allocation in this fixture, CKB | 54,756 | 31,900 | 31,980 |

The fixture budgets 100 CKB above the ELF byte count. The successful
conversion and withdrawal now use one header syscall each. Missing
headers still take one syscall. Deposits use none. The saved cycles
come with 80 extra ELF bytes and 64 additional observed stack bytes.

### Identity and rejection order

Changing the ELF changes the Logic script hash and the xUDT owner
argument. For the wrong-owner conversion, Logic rejects with 11 and xUDT
with −52 on every deployment. On the guarded deployment the xUDT hash
sorts first. On both the original and single-read deployments Logic
sorts first. The [checker](check.mjs) checks both groups, their order
and the node's first error on the same signed transaction. Other
deployments can give a different order.

[Developer and Architect evidence](first/evidence.json) covers three
signed Logic transactions per pair in each mode. The transfer executes
external scripts. This trial stops at the withdrawal request. It makes
no production equivalence claim and leaves the [historical receipt
benchmark](../receipt-order/) unchanged.

## Reproduction

Use Git with this repository's history, Rust 1.97.1, Node 22.18 or newer,
tar, patch and sha256sum. Build the CellScript CLI at [compiler.rev](compiler.rev)
and keep the commit available in the supplied compiler clone. From this
repository root run

```sh
export CELLC=/absolute/path/to/cellc
research/optional-rate/replay.sh /path/to/CellScript --saved
export CKB_BIN=/absolute/path/to/ckb
research/optional-rate/replay.sh /path/to/CellScript --fresh
```

The [driver](replay.sh) extracts the reference files at [driver.rev](driver.rev),
then extracts the pinned node harness for each variant. It verifies both
ELF identities, the saved file digests, the original and translated
transactions and the measurements. The [patch](node.patch) applies only
to the temporary driver. The SDK uses a source archive from the recorded
compiler commit. The control uses saved receipts in both modes.

Use the CKB build at [node/ckb.rev](../../node/ckb.rev) for fresh chains.
Fresh receipts stay under the printed target directory. To reuse compiled
dependencies, set `RATE_CACHE` to a dedicated absolute directory outside
the source tree. The saved run needs no live node.
