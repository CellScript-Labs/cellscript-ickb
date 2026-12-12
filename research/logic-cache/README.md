<!-- SPDX-License-Identifier: MIT -->
# Matching iCKB deposits and receipts

A receipt can represent several deposits of the same amount. Checking only
the total quantity and value loses the individual amounts. For example, one
deposit each of 1,000 and 2,000 does not match two receipts for 1,500.

The selected source [logic.cell](../../src/logic.cell) caches each
receipt's amount and remaining quantity. At most 32 receipt entries are
cached. For up to 32 deposits, it also caches the amounts. Above that limit
it reads the deposits from the outputs again. Each deposit must decrement a
positive quantity for exactly its amount. Equal initial total quantity means
all quantities have been exhausted after the last successful match.
More than 32 receipt entries use ordered checks and a complete scan.

## Why keep quantities

The previous cache expanded each receipt into individual units. A shuffled
33-deposit transaction exceeded that cache. With four deposits sharing a
single receipt the fixture still fits in 64 outputs including change.
Caching quantities reduced Logic cycles for that transaction from 8,671,139
to 770,137. Rust used 674,267. Across the 11 boundary cases the decrease
from the expanded cache was 59.91%. The tradeoff on the main cohort was
0.65% more cycles, 592 extra ELF bytes and 432 extra peak stack bytes.

Each row below uses the same 136 primary Logic groups and a separate set of
11 boundary groups. Cycle counts are sums with one observation per fixture.
The stack and touched guest page figures are maxima on the main set, in
bytes. Stack uses the observed stack pointer displacement. The three
secondary Type groups, independent DAO checks and fallback probes are
excluded from these sums.

| Profile | ELF bytes | Stack | Touched | Main cycles | Boundary cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust reference | 54,656 | 2,784 | 602,112 | 15,856,284 | 6,532,958 |
| default | 27,928 | 8,272 | 45,056 | 25,709,965 | 57,335,336 |
| no-inline | 26,176 | 7,264 | 40,960 | 25,541,347 | 56,839,994 |
| ordered | 28,904 | 8,304 | 45,056 | 18,771,744 | 33,466,067 |
| cached | 31,008 | 9,104 | 49,152 | 11,961,933 | 15,988,473 |
| cached-no-inline | 28,136 | 8,064 | 40,960 | 11,849,730 | 15,839,195 |
| **claims-default** | **31,600** | **9,536** | **49,152** | **12,039,127** | **6,410,114** |
| claims-no-inline | 28,664 | 8,496 | 45,056 | 11,924,515 | 6,358,082 |

The names preserve the experimental sequence. `default` scans outputs for
each deposit amount when there are multiple amounts. `ordered` first tries
forward and reverse order. `cached` adds the expanded cache.
`claims-default` is the selected source under ordinary compiler settings.
Each `no-inline` run disables only the inlining pass for its paired source.
The selected source saved 24.07% of the reference's main cycles, while its
observed stack grew by 6,752 bytes. An optimization for this sample can have
a different effect on other workloads.
Across the eight accepted boundary rows the selected source used
4,697,682 cycles and Rust used 4,629,984 (+1.46%). The three rejected rows
used 1,712,432 and 1,902,974 respectively, enough to bring the combined
sum below Rust by 1.88%.

All seven profiles agree with Rust on 79 acceptances and 57 rejections in
the main cohort, and eight acceptances and three rejections at the cache
boundary. Five main exits differ, two missing headers (2 to 46) and three
synthetic arithmetic overflows (−1 to 49). Fixtures use synthetic headers
and an always-success user Lock. These results cover script execution.
Signed node acceptance and protocol equivalence remain separate questions.

## Limits of the DAO and the fallback

In two separate rows, both Logic implementations accept 64 and 65 outputs.
The pinned DAO accepts 64 and rejects 65 with −18, causing rejection by the
whole script verifier. A balanced creation with 33 positive receipt entries
needs at least 33 deposits. To exercise the larger fallback independently,
[fallback.rs](fallback.rs) adds 33 distinct shuffled receipts, 33 deposits
and change in a disposable test copy. A second probe shifts two amounts by
opposite one-shannon increments. Both probes exceed the DAO limit and both
whole transactions reject in every run.

| Probe | Logic exit | DAO exit | Rust cycles | claims-default cycles | claims-no-inline cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| Matching | 0 | −18 | 699,852 | 9,127,792 | 9,027,826 |
| Equal sum, different amounts | 10 | −18 | 678,785 | 2,046,521 | 2,027,319 |

## Reproduce

From the repository root, use Node.js 20 or later, Git, GNU patch and the
pinned Rust toolchain. The first command checks the frozen data offline.
The other commands prepare dependencies and run the complete study.

```sh
node research/logic-cache/evidence.mjs
./scripts/prepare.sh
node research/logic-cache/replay.mjs
```

[arms.json](arms.json) pins all source and ELF hashes plus the SHA-256 of
each full JSON file. The selected pair uses [docs](../../docs) and
[docs/logic-no-inline](../../docs/logic-no-inline) directly. The other
profiles store each row's Logic cycles and whole verifier cycles in that
order, with optional stack, touched bytes and script hash overrides. The
row order follows the default snapshots. [evidence.mjs](evidence.mjs)
reconstructs all 21 files and checks their original hashes.

[replay.mjs](replay.mjs) stages a temporary crate with the locked
dependencies and copies of [examples/logic.rs](../../examples/logic.rs)
and [tests/logic.rs](../../tests/logic.rs). It applies `cached.patch`,
`ordered.patch` and `default.patch` in sequence to the temporary source
and verifies the source hash at each step. CellScript `1f465296` compiles
each source twice with the existing strict ProofPlan and independent
artifact checks. Only the seven listed configurations enter the VM study.
Each group has a 100 million cycle limit. The runner checks the measured
files against the frozen hashes, runs the two extra probes for the selected
source under both profiles and removes its temporary build tree.

All new code and documentation use the repository [MIT license](../../LICENSE).
The pinned upstream artifacts retain their original attribution and terms.
