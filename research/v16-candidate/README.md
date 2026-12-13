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
