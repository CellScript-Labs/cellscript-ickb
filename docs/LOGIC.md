# iCKB Logic on real transaction data

[Logic](../src/logic.cell) is a separate implementation of the [upstream entry](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic/src/entry.rs) and [Cell classification](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic/src/celltype.rs). The conversion helper comes from the [historical model](../src/ickb_logic.cell). The model remains an independent benchmark. See [attribution](../NOTICE.md).

## Repeat the unchanged tests

Use Linux with Bash, Git, GNU coreutils, jq and the repository's pinned Rust 1.97.1 toolchain. Install Rust 1.95.0 for the upstream workspace. Both Cargo builds enforce their existing locks. Run from the repository root.

```bash
rustup toolchain install 1.95.0 --profile minimal
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 ./scripts/logic-upstream.sh
```

The [script](../scripts/logic-upstream.sh) compares contract, schema, deployment and build paths at `f7bbf7fe` and `567e95c9`. All four current release files also match archived binaries at `9120a799`. The test suite comes from `567e95c9`. The original revision's own test differences remain in the [migration record](ICKB_MIGRATION.md).

[The builder](../examples/logic.rs) stages three independent directories under `target/logic.XXXXXXXX`. The same upstream library test executable runs serially in each. `CAPSULE_TEST_ENV=debug` chooses the staging directory `build/debug`, populated with release binaries. Only `ickb_logic` changes. The script saves each process exit, log, test inventory and difference list and compares the resulting report with [the checked-in result](logic-upstream.json). A successful comparison means **only the deployment hash assertion failed** in each replacement run. Any missing test, new failure, changed status digest, changed group or exit in a failing assertion, or changed deployment identity fails the comparison.

| Logic ELF | Bytes | Passed | Failed | Ignored | Passed under `tests::ickb_logic::` | Test process exit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original release | 54,656 | 266 | 0 | 2 | 67/67 | 0 |
| Default compiler | 33,672 | 265 | 1 | 2 | 67/67 | 101 |
| Inlining disabled | 30,168 | 265 | 1 | 2 | 67/67 | 101 |

Both replacements now report exit 2 on all four missing HeaderDep paths and exit −1 on the overflowing sum. The remaining assertion compares the deployed data hash with the Rust release. Changing the program changes that identity. The original expected hash stays in the upstream test.

Run the [original suite](LOGIC_LEGACY.md) with the same binaries to reproduce the two pre-existing failures at `f7bbf7fe`. The old and current test suites use different host dependencies.

## Paired script executions

The [test harness](../tests/logic.rs) creates 149 distinct normalized fixtures. The same requests carry input and output roles, Cell data, capacity, arguments, change, headers, raw witnesses and external dependency identities. It derives the matching Logic and token identities for each deployment. It checks exact group exits and transaction sizes, then runs the full script verifier separately. Tests use synthetic headers, a 10,000 shannon fee and an always-success user Lock. The original DAO, xUDT and Owned-Owner programs retain their exact binary digests. The group ceiling is 100 million cycles. A stepped replay measures guest stack displacement and touched pages. Neither measures host RSS.

[Main cases](logic.json) include all 23 unique requests in the 24 archived conversion inputs. Each exact payment is paired with an extra-unit attempt. Other cases exercise repeated amounts, permutations, mixed inputs and incorrect allocations. Of 136 primary groups, 79 accept and 57 reject in every profile. Numeric exits match the reference in all 136 cases, including two missing headers and three overflow paths. Three cases also execute a secondary Logic Type group, excluded from the primary totals.

| Main group series | ELF bytes | Code Cell CKB | Cycles summed over 136 | Accepted transaction cycles summed over 79 | Maximum stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 54,656 | 54,717 | 15,856,284 | 13,340,040 | 2,784 | 602,112 |
| Default | 33,672 | 33,733 | 10,173,906 | 9,230,876 | 7,600 | 49,152 |
| [Inlining disabled](logic-no-inline/logic.json) | 30,168 | 30,229 | 10,048,946 | 9,148,698 | 6,560 | 45,056 |

The capacity estimate adds 61 occupied bytes for the capacity and a standard 20-byte argument Lock. The default program cuts main group cycles by 35.8% and uses 4,816 more stack bytes than Rust. Disabling inlining is a separate diagnostic. The standard build uses the unmodified optimizer. These comparisons use the same fixtures across Logic implementations. They measure a different workload from the historical [0.17 model tests](ICKB_MIGRATION.md).

[Eleven boundary cases](logic-edges.json) vary the deposit count around 32, change the order and include three equal-sum mismatches. All exits agree. Primary cycles total 6,532,958 for Rust, 4,994,630 by default and 4,957,502 [without inlining](logic-no-inline/logic-edges.json). On the eight accepted cases alone, Rust takes 4,629,984 group cycles versus 3,681,947 by default. One receipt can cover multiple deposits.

[Two output-count tests](logic-dao.json) and their [diagnostic replay](logic-no-inline/logic-dao.json) check the independent DAO verdict. Both Logic implementations accept at 64 and 65 outputs. The original DAO accepts 64 and rejects 65 with −18. Both complete verifiers reject the latter. This distinction matters when a wallet offers a batch. A Logic pass alone cannot authorize it.

## Accounting and authorization

One parameterless `verify` entry executes under the input deposit Lock and the receipt Type. Both roles inspect the entire transaction. The executing script has empty args. Any output Lock with the same code hash and hash type must also have empty args. The candidate models the observed allocation failure for serialized output Locks above 256 KiB. This is a compatibility assumption about the pinned executable and does not reproduce arbitrary allocator pressure.

* A Logic-locked Cell requires the DAO Type and exactly eight zero data bytes. New unoccupied deposit amounts must fall within 1,000 to 1,000,000 CKB inclusive.
* Receipt data begins with a little-endian `u32` quantity and a little-endian `u64` amount per deposit. The output quantity must be positive. The input conversion follows the upstream handling of zero. xUDT uses the first 16 bytes as little-endian `u128`. The output amount must fit in `u64`. These two prefix reads admit trailing bytes.
* Every receipt or deposit input uses its own committed header rate. For amount A and rate R, first compute V = floor(A × 10¹⁶ / R), then deduct floor(max(V − 10¹³, 0) / 10). A receipt multiplies this result by its quantity **after** rounding. Check that incoming xUDT plus converted receipts equals outgoing xUDT plus redeemed deposits.
* Logic reads no witness. Authorization of a receipt spend belongs to its Lock. The [upstream recipient tests](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/tests/src/tests/ickb_logic/phase2_recipient_binding.rs) accept reassignment with weak Locks, and reject tampering after signing a secp256k1-protected receipt. Those cases also exercise a mixed signed and weak input set. The tests use local verification.

### Output matching

Count deposits and sum receipt quantities. Check equality and compare amounts. One common positive amount needs only the total. Otherwise cache up to 32 receipt amounts and their remaining quantities. Consume one positive unit of a matching amount for each deposit. Repeated receipt keys work because units of the same amount are interchangeable. Equality of totals implies all units have been consumed. Keep up to 32 deposit amounts locally. For more deposits, stream the validated outputs again.

More than 32 receipt Cells trigger an exact fallback. First try matching the deposit stream forward and backward. If both orders fail, count the full multiplicity on each side for every deposit amount. Equal totals exclude orphan receipt amounts. The last step can cost quadratic time. This preserves arbitrary order without a hard count limit in Logic. External DAO constraints and VM resource limits still apply.

[Seven measured variants](../research/logic-cache/) preserve earlier scans, key caches and the chosen quantity cache. The additional 33-receipt fallback experiment runs outside the valid DAO output limit. It is excluded from the 149 rows.

## Evidence boundary

Compiler `43aa64ee` builds both variants with `DenyFailClosed`. Independent artifact checks and strict metadata validation pass. Both produce 14 context reads. The default ProofPlan has 56 records and the diagnostic variant has 79. Both have two checked missing-header exits. Inlining changes the proof record ordinals. The projection removes only those ordinals from the two failure records after verifying their exact feature and exit. It also omits origin, scope, reads and coverage across the plan. Both projections contain 37 distinct records. The report preserves each complete plan digest. Matching projections alone cannot establish equivalent control flow or accounting.

The nine historical strict findings remain on the old model entries. This program implements the arithmetic directly. Acceptance of its emitted check records does not prove an asset conservation theorem or resolve those earlier obligations.

All three Logic deployments use Data1 and empty args. xUDT retains its binary and appends flags `00000080` to the active Logic script hash in its own args. Changing the Logic ELF changes both script identities. The report gives each exact hash. This experiment assumes corresponding new Cells and does not migrate existing assets, replace deployed code, or independently certify DAO, xUDT or user Locks. See the [signed trials](SIGNED_LOGIC.md) for deposit, conversion, transfer and phase-one withdrawal. The [bundle replay](../research/logic-admission/) is a separate check. The compiler’s CKB target requires Data2. Treat every Data1 run here as an execution experiment outside that target contract.
