# iCKB Owned-Owner · Function stack costs

The [earlier compiler comparison](../../docs/development-040/README.md) recorded a peak stack increase. We held the [source](../../src/pair.cell), original binaries, script groups and inputs fixed. All 48 primary exits agree with the reference (16 accepted and 32 rejected). The [new execution records](pair.json) include deployment hashes. No measured group costs more cycles, stack space or touched memory on the candidate than on the development control.

| Compiler | ELF bytes | Sum of primary group cycles | Maximum observed stack bytes | Peak touched bytes | ProofPlan records |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Public 1f465296](../../docs/pair.json) | 12,152 | 3,319,476 | 6,288 | 24,576 | 44 |
| [Control 62a06efd](../../docs/development-040/pair.json) | 12,208 | 3,320,948 | 7,504 | 24,576 | 66 |
| [Candidate 7d1388ac](pair.json) | 12,064 | 3,317,006 | 4,384 | 24,576 | 66 |

Another 24 Type groups execute on the same transactions. Their separate cycle totals are 1,502,698, 1,503,450 and 1,501,596. All 24 exits agree. Each sum counts one run. Peak stack is the maximum displacement of the guest stack pointer. Touched memory counts guest pages. The code Cell estimate assumes 61 occupied bytes in addition to the code, giving a saving of 144 CKB of occupied capacity per code Cell against the control. Neither group cycles nor deployment capacity estimate a transaction fee.

## Why a helper costs stack

The [before](before.rev) and [after](after.rev) revisions straddle the introduction of a 96-step limit on single-use inlining for selected artifacts. Rebuilding reproduced the public and development ELF hashes respectively. The call to `in_order` now needs a separate frame. The intermediate plan had 57 records. Typed block counts in [the measurements](measurements.json) are distinct from the compiler's step budget.

On the peak path, 80 entry bytes plus 3,056 for `verify` and 3,152 for `side` originally gave 6,288. Splitting `side` into 2,464 and 1,904 bytes for `in_order` gave 7,504. The candidate uses 2,016, 1,424 and 864 respectively. `empty_args` runs on a separate path.

The candidate keeps the inlining budget. It reserves the final expression and runtime scratch regions according to the emitted operations. Functions with neither save 1,168 bytes. Expression-only functions save 1,040. Checked record indexing retains the required scratch region. The [control](control.rev) and [candidate](candidate.rev) have identical serialized runtime plans, action effects and per-function typed block counts. Their ELF identities differ. Changing an existing deployment or signing an updated transaction needs separate review.

## Reproduce

From the repository root, use Node 22.18.0 to verify the frozen measurements. This is the CI check.

```bash
node research/function-frames/check.mjs
```

For live builds, use a full clone containing [the protocol pin](source.rev) (`683fcfa13`), the standard project prerequisites and a separate compiler clone containing all four exact commits above. Some compiler commits were local during the study. The runner stops if an object is absent. It uses Git archives and a [harness patch](review.patch) in separate temporary directories under `target`. It checks the compiled artifacts, including sidecars, then runs the control and candidate in CKB-VM twice each and compares the full files. No signed-node run is claimed for these two builds.

```bash
CARGO_BUILD_JOBS=5 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  ./research/function-frames/replay.sh /path/to/CellScript
```

Retain the public compiler pin for the ordinary build. These measurements apply to the named cases and compiler revisions. Independent artifact validation checks the generated boundary. It cannot establish full protocol equivalence.
