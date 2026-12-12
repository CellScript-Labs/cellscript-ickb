# Two admission modes on the order settlement

The [public experiment](SETTLEMENT.md) uses 1f465296. An independent local review on 2026-12-12 used compiler commit `3ebcd53b3ccdc004ea1a9878631c065d0890edfc`. The latter was unavailable from the public compiler repository at review time. Both report 0.33.0-alpha.2. The commit and full host lockfile identify the toolchain. The public CI job cannot attest this additional run.

## Reproduce the optional review

Provide an independent Git checkout containing the exact compiler revision to the [runner](../scripts/review-modes.sh). It extracts the committed tree in a fresh ignored directory, along with pinned SDK, benchmark and Nervina sources. No compiler worktree is modified. Rust 1.97.1 uses a [separate Cargo lock](../composition/review/Cargo.lock) because the newer checker adds a base64 dependency. No compiler source is included in this repository.

```bash
./scripts/review-modes.sh /absolute/path/to/independent/compiler
```

The [review](../composition/review/review.rs) runs the settlement construction and CKB-VM controls for that compiler. It then resolves a local dev environment with the fixture chain identity, freezes the two packages offline, and builds both assurance products. The [Recipe](../composition/review/recipe.json) places the two order inputs and the successor and payment outputs. Each child names the exact Lock, entry and physical input port. The Recipe orders the children before settlement. Prices and amounts come from the fixture. No matching service or solver is implied.

| Check | Developer | Architect |
| --- | --- | --- |
| Artifact admission | Rebuild locked sources and compare emitted files | Verify ELF, metadata, lowering and source map |
| Recipe acceptance | Compiled projection | Checked bundle |
| Materialization | Trusted local compiled admission digest | Independent artifact report |
| Result | 788 bytes | Same 788 bytes |

Duplicate children fail planning. Reversing the two children fails both bundle checks. Using the independent materializer on a compiled report, or supplying a different admission digest, fails. Both products reproduce the exact bytes verified by the three Script groups. This is one shared execution result. The original xUDT remains external. Neither mode signs or confirms a transaction here.

## Cost separation

[Review observations](../composition/review/modes.json) and [public replay](settlement.json) use the same business inputs and verifier. The later compiler changes the DEX ELF and its deployed code identity. The serialized transaction hashes differ between compilers.

| Measured property | Public 1f465296 | Review 3ebcd53b |
| --- | ---: | ---: |
| Limit Order Lock bytes | 9752 | 9752 |
| Limit Order cycles | 39044 | 39044 |
| DEX Lock bytes | 6464 | 6480 |
| DEX cycles | 44035 | 44056 |
| Foreign xUDT cycles | 18699 | 18699 |
| Transaction cycles | 101778 | 101799 |

The 21-cycle and 16-byte DEX increases are recorded for this case. They do not establish a protocol change or a general trend. Neither result closes the historical model's nine strict findings. See the [feedback register](../CELLSCRIPT_FEEDBACK.md).
