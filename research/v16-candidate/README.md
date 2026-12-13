# iCKB differential observations at authoring v16

Two exports from a clean [compiler revision](compiler.rev) and one
runner reproduced 187 scenarios. Both implementations accepted the same
37 and rejected the same 150. The [record](records.json) binds every
scenario name, outcome and stable execution object. Each SHA-256 uses the
compact JSON representation in exporter key order after removing only
the two per-run transaction context hashes. The independent
[envelope check](../candidate/check.mjs) also verifies the full candidate
digest, runner, lockfile, benchmark, claim manifest and all four measured
Script groups. Across both runs the stable row digest was
`0x4e05bb3059586f786811e54c11aa7478bd7c094250db862e11b8d8667809ca78`.

This reproduces the [earlier differences](../receipt-order/). Compared
with the historical 0.36 observations, 173 translated artifact identities
changed. Ten accepted transactions saved 36 cycles each. In two rejected
transactions the first failure changed between 48 and −52 when group
order changed. Neither code matches the original iCKB exit 11 there.
The archived zero transaction cost on rejected rows means unmeasured.
This is VM evidence. Separate [node trials](../dual-sdk/) cover the
native Logic port.

The status remains `NOT_PROVEN` with no production claim. This study
changes neither the [reviewed benchmark](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505)
nor the strict compiler gate. Authorship and data sources are recorded
in [NOTICE.md](../../NOTICE.md).

## Reproduce

With Rust 1.97.1, Node 22 and Git, run `research/v16-candidate/replay.sh`
from the repository root. The runner reads the pinned SDK, compiler and
benchmark. Set `CELLSCRIPT_REPO`, `CKB_SDK_REPO` and `BENCHMARK_REPO`
to absolute local mirror paths for an offline Git replay. The script
prints the work directory and leaves the generated matrices, provenance
and runner there. [The final comparison](record.mjs) checks both exports
against each other and every entry in this record.

## Fixed BLAKE2b checker

At [97d7eacd5](checker.rev) two further clean exports reproduced all
187 stable execution records and the four group observations, with
the same historical benchmark and SDK. The only new expected value
is the compiler revision. Run `research/v16-candidate/replay.sh --fixed-hash`
to select it. The replay verifies the recorded baseline identity,
candidate bytes, runner and per-scenario digests independently for
each export. Both candidates remain `NOT_PROVEN`.

## Rehearsing a matrix change

Run `research/v16-candidate/replay.sh --rehearse` to repeat both exports
at [498086a9d](https://github.com/CellScript-Labs/CellScript/commit/498086a9dd17717c7ef34802a6ce3def8dcd6ad8)
and diagnose the two test results below. The command uses a disposable
checkout. It first runs the complete serial `ickb_diff` suite against the
pinned benchmark. For the second run it replaces only the matrix with the
first unapproved export, then restores the original bytes. Neither run
changes the claim manifest. The final check requires a clean checkout.

| Suite input | Passed | Failed | Ignored | Failure diagnosis |
| --- | ---: | ---: | ---: | --- |
| Pinned benchmark 9120a799 | 51 | 173 | 1 | Each failed scenario and both executable hashes match a changed identity |
| Candidate from the same runner | 222 | 2 | 1 | Structure and claim coverage require production approval |

The [diagnostic](rehearsal.mjs) requires both suites to fail in exactly
the recorded ways. It checks every differential test name against the
first run and requires all 187 to pass with the candidate. The ignored
test is the maintenance exporter, executed separately twice. The
[historical comparison](../receipt-order/failures.mjs) checks the two
executable hashes per failure against the actual matrices.

This isolates the outstanding review decision. The two changed first
failures remain visible. Both candidates retain `NOT_PROVEN` and
`production_equivalence_claim = false`. A successful diagnostic leaves
the compiler gate failed and the published benchmark unchanged.

## Signing checkpoint compiler

Run `research/v16-candidate/replay.sh --checkpoint` to select
[6829f158a](https://github.com/CellScript-Labs/CellScript/commit/6829f158a4045d6fe302a36e22180d280b538465).
Two clean exports reproduced the 187 stable rows and all four group
observations above. The serial suite again reported 173 changed
executables against the historical pin. With a temporary candidate, all
187 differential tests passed and both production checks rejected the
candidate. The source pin, claim manifest and reviewed benchmark were
unchanged after the replay.

This checks the VM observations at the compiler revision that introduced
session v6. The historical harness exercises no signing checkpoint API.
The two wrong-owner cases still have the exit ordering documented in
[the group study](../receipt-order/). Keep the candidates at
`NOT_PROVEN` with `production_equivalence_claim = false`.
