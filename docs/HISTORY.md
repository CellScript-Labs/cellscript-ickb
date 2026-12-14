# Public replay of the historical iCKB group costs

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/HISTORY.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

The historical [study](ICKB_MIGRATION.md) used a local review compiler. The same 37 successful scenarios now run from this repository at the public compiler pin [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8). Their 38 selected groups reproduce every recorded review ELF SHA-256, ELF size, cycle total, stack displacement and touched page count. The dual-role Owned-Owner scenario accounts for the extra group.

## Run from a clean checkout

Use the Linux prerequisites in [README](../README.md) with Git, GNU coreutils, Bash, jq and Rust 1.97.1. Use separate checkouts or run these commands sequentially.

```bash
./scripts/check.sh
./scripts/history.sh
```

The first command verifies all historical execution records and writes a separate unapproved candidate. It also measures the 37 successful cases once. The [second command](../scripts/history.sh) fetches four historical commits into disposable bare Git repositories under `target`, checks the manifest, source copies and archive identities, and repeats the live group measurement twice. It compares the resulting TSVs byte for byte, recomputes [the summary](history.json) and fails on drift. No working compiler checkout, development revision, sibling SDK, old Rust toolchain or access to a private branch is needed.

The [group observer](../tests/ickb_diff/group_history.rs) selects test names and roles from the existing [frozen inventory](ickb-groups.tsv). It calls the same transaction constructors and normal assertions as the differential tests. An independent replay checks the scheduler exit and cost, and validates the SHA-256 of the single executed VM in each selected group. The measured output is `target/public-groups.tsv`. The original three snapshots stay intact. The old and closure side costs come from the preserved TSV. The [historical procedure](ICKB_REPLAY.md) documents the separate steps needed to regenerate those measurements. This public check does not rebuild the unpublished compiler.

## Four historical trees

| Stored matrix | Paired rows | Same normalized fixture as review | Matched accepts | Changed first CellScript-side exit |
| --- | ---: | ---: | ---: | ---: |
| [0.17 release](https://github.com/CellScript-Labs/CellScript/tree/91ac6e73d23022ebfdeb61bf8fc4296d6199abc1/tests/benchmarks) | 75 | 56 | 11 | 8 |
| [Protocol closure](https://github.com/CellScript-Labs/CellScript/tree/36c4c3664f9c15cb132de8bac9301c0cb8c5e99e/tests/benchmarks) | 187 | 183 | 37 | 3 |
| [Archive main at review time](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/0e18ccd97bd75cac7de9211dc8d344c0bc08942f) | 187 | 183 | 37 | 6 |
| [Pinned archive revision](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505) | 187 | 187 | 37 | reference |

The archive pin descends from its recorded main revision by 12 commits. The tree diff affects two READMEs, three specifications and the matrix. The original binaries, 24 model fixtures, two direct VM fixtures, claim manifest and historical reports remain unchanged. The public check compares all three migrated models byte for byte against the pinned archive. For the separate original and latest protocol comparison run [upstream.sh](../scripts/upstream.sh). It checks all four release programs at four upstream revisions and runs upstream tests.

The [comparison](../scripts/history.jq) joins unique scenarios and requires identical verdicts. For each unchanged normalized fixture it also requires equal reference binary hash, exit, transaction size and failure mode. The changed-exit column includes rows with different inputs. Inspect `same_fixture` in the summary before interpreting a change. The 19 changed 0.17 fixtures include two receipt mints. Both are excluded from cost comparisons. Rejection zeros are unavailable costs. Historical status flags are stored claims from specific snapshots. The public comparison makes no production claim.

## Public compiler against 0.17

| Successful cohort | Cases / groups | Group cycles | Unique ELF bytes | Largest stack bytes | Largest touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| DAO and Owned-Owner, comparable guards | 6 / 7 | 90,543 → 72,105 | 36,448 → 12,416 | 67,168 → 1,632 | 16,384 → 12,288 |
| All matched accepts | 11 / 12 | 130,223 → 192,332 | 58,968 → 32,584 | 67,168 → 2,848 | 16,384 → 16,384 |

On the narrower comparable cohort cycles fall 20.36%. Across all matched accepts they rise 47.69%. The expanded deposit and order checks change the workload. Matching inputs do not establish identical guards. The two rows overlap. From the later closure snapshot all 38 groups total 736,500 → 576,674 cycles. These are scenario programs. Whole models, standalone protocol entries and end-to-end signed transactions have different costs and proof boundaries.
