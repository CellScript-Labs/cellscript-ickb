# Reproducing the iCKB candidate evidence

Run `./research/candidate/replay.sh` from the repository root with Rust 1.97.1, Node 22.18.0, Git and tar. The script checks out the [compiler](compiler.rev), its [benchmark gitlink](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505) and the [Rust SDK](../logic-admission/sdk.rev) in a new directory under `target`. To use local Git mirrors, set `CELLSCRIPT_REPO`, `BENCHMARK_REPO` and `CKB_SDK_REPO` to absolute paths. Revision checks still apply.

| Input to the exporter | Compiler revision | Benchmark revision |
| --- | --- | --- |
| Clean pinned checkouts | `731a4af52` | `9120a799` |
| Untracked file in compiler root | null | `9120a799` |
| Both source archives under this repository | null | null |

The first two runs use the same executable. The archive uses a separate build directory. Each run prints the location of its raw `matrix.json` and adjacent `provenance.json`. Keep these together with the runner and log when reviewing an individual measurement. The observed revision describes the source checkout during measurement. The runner digest identifies the actual executable. The pair alone cannot prove a reproducible build.

[The independent check](check.mjs) recomputes SHA-256 for the runner, Cargo lockfile, reference matrix, claim manifest and candidate before comparing rows. It checks 37 accepts, 150 refusals and the four [receipt and token observations](../receipt-order/report.json). Only the two per-run context digests per row are omitted from the stable row comparison. The raw bytes remain covered by the candidate digest. To compare the full envelope against the older study, the checker restores the old inherited revision on a separate in-memory copy after checking the new value.

This replay measures agreement on the historical samples. It preserves the two changes in first transaction failure, the historical zero placeholders for unmeasured refusal costs and all other differences documented in the [earlier comparison](../receipt-order/). Every candidate must retain `NOT_PROVEN` and `production_equivalence_claim = false`. The strict compiler gate continues to compare against the reviewed reference.
