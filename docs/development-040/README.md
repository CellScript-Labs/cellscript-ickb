# Owned-Owner on the 0.40 development branch

This separate experiment keeps the public compiler pin and snapshots intact. The [comparison record](comparison.json) pins the translation, compilers, executables and per-corpus file hashes. The two development commits were local at measurement time. Reproduction of those builds requires those Git objects.

The table compares public `1f465296` with local `5ee88b677` on the same translation sources and fixed upstream programs. The pre-fix control `3ebcd53b` and the current development compiler produced identical ELF bytes. The differences below therefore predate the selector and native build corrections. The development change requires metadata schema 80. Regenerate proof records and any metadata-bound bundles on upgrade.

| Public and replay data | Pairs | Group cycles, sum | Peak stack displacement, bytes | Peak touched bytes | Cases with more cycles |
| --- | ---: | ---: | ---: | ---: | ---: |
| [pair.json](../pair.json) · [replay](pair.json) | 48 | 3,319,476 → 3,320,948 | 6,288 → 7,504 | 24,576 → 24,576 | 48 |

ELF length changed from 12,152 to 12,208 bytes. The selected EffectFacts matched. Runtime ProofPlan record counts were 44, 57 and 66 for the public, pre-fix and current builds respectively. The strict report returned zero issues. Record counts reflect the compiler's description of checks and do not establish equivalence.

## Reproduction and limits

Run `./scripts/check.sh` at the recorded source revision for the public control. Use a separate scratch copy for each development revision. Select `Action(verify)` from `src/pair.cell` with Rust 1.97.1, the CKB profile and RISC-V ELF target. Validate the artifact and check the sidecars independently. Match its digest to the comparison record before replay.

Use the pair test in `tests/pair.rs`. In the review copy the exact per-action proof record count is 19 instead of the public 17. Keep the assertion on every runtime status. Use `composition/review/Cargo.lock`. The claim rows also run a second Type group. The table counts the primary group once per fixture. All 24 secondary upstream groups stayed fixed and all translated secondary exits matched their public values.

The original tests write measurement files under `target/` before checking the public snapshots. Each development replay reached that final comparison and failed there. Keep that failure visible. Compare the generated file to the separate replay file linked above and check the upstream rows, fixture parameters, transaction sizes and exits against the public data. Two runs produced identical measurement files. All 48 upstream rows and translated exit values were preserved. Script hashes and dependent digests can change when replacing an ELF. No deployment or full protocol equivalence is claimed.

## Separate order settlement

In an isolated copy of the order review, the only change to the signed replay scripts was the compiler revision in `scripts/review-modes.sh`. With local `5ee88b677`, both `--saved` and `--live` passed against CKB 0.207.0. Developer and Architect materialized the same 788 transaction bytes in each run. Each settlement used 101,799 cycles, matching the original `3ebcd53b` review. The new posting and deployment have their own identifiers. The public compiler experiment measured 101,778 cycles and retains its separate receipt.
