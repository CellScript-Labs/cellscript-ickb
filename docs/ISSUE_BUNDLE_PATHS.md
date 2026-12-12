# Distinguish checkout provenance from portable ProtocolBundle identity

Unfiled issue candidate for CellScript 1f465296, package 0.33.0-alpha.2. Medium severity for reproducible builds and review. No change in transaction behavior was observed.

## Reproduce

Run `./scripts/check.sh` in two distinct absolute clone directories. Compare `target/settlement/limit.elf.meta.json`, `order.elf.meta.json`, `report.json` and `tx.mol`. At [2a74d2b](https://github.com/CellScript-Labs/cellscript-ickb/tree/2a74d2b77242288d88c44c08b6daae107cbd287e) the test compares against the first host's recorded bundle digest. The [CI replay](https://github.com/CellScript-Labs/cellscript-ickb/actions/runs/48960655259) stopped there. Both versions write the reports before checking the snapshot.

| Location | Native bundle digest |
| --- | --- |
| Initial checkout | `3cbce33eddb491e26b335dbd26eef6255b28bac7027ab180342f3fd5c40c1bc3` |
| Second local clone | `a7151e91ca33767e1fa16de9e153e2459f793c550d2886b0bffa4e4a87c80c2d` |
| GitHub runner | `f106bdd38fea2bef1d87a4fe9ba399036d77a3923f5daacdb07487cbb7890051` |

The local metadata differs in the absolute entry path and source_hash. The source_content_hash agrees. The two metadata hashes and the bundle digest then differ. The two exact handles, ELFs, all 788 transaction bytes and group results agree. The CI observation differs from the initial one only in the two occurrences of the bundle digest.

## Expected behavior

Document which identity can be compared between build hosts. Consider a versioned, package-relative identity alongside exact local provenance. Retain full admission, path confinement, closure and tamper checks. Absolute paths may intentionally distinguish builds, so this is a portability question.

## Consumer checks

The [test](../tests/settlement.rs) keeps the full report, verifies the independently recomputed materialization hash and rechecks the on-disk input byte for byte against the in-memory report. It checks each source path, source file digest and canonical metadata hash. The regression snapshot separately pins the portable source content, exact handles, verified bundle IDs, transaction and VM rows. A diagnostic SHA-256 covers the remaining resolved fields after extracting the two validated metadata hashes. The projection is never passed to a checker or materializer. A changed report still fails admission.
