# Standalone iCKB evidence · 2026-12-13

## Reference and coverage

[Upstream revision](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46) · [Entry source](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic/src/entry.rs) · [Entry history](https://github.com/ickb/contracts/commits/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic/src/entry.rs)

The implementation repository owns the adapted harness. The original Git history and claim decisions remain in the pinned equivalence repository.

The migration retains the Logic, Limit Order and Owned-Owner models and the existing double-sided transaction experiments. Receipt conversion and the order value predicate also run against the latest upstream vectors.

The frozen release binaries are treated as foreign dependencies. The Rust script suite, DAO, secp256k1, xUDT, Molecule layouts and signed MetaPoint distances remain visible in the evidence.

The [research baseline](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505) stays at its historical commit. This separate repository allows handover of the implementation, tests and build independent of the compiler's worktree. The initial sources match the three pinned files byte for byte.

The [transaction-wide Logic entry](LOGIC.md) compares 136 primary, 11 boundary and two DAO fixtures, plus two versions of the unchanged upstream tests. The [original test suite](LOGIC_LEGACY.md) and current host suite have different expectations. The new program validates its own accounting directly. The model obligations below remain open.

The new [Owned-Owner replay](PAIR.md) runs both Script roles with the original unmodified DAO identity. All 48 transaction pairs match, including numeric exits. The broader upstream suite retains two differences. These tests have separate evidence from the original 187 rows.

See [native Limit Order replay](MATCH_ORDER.md) for a separate Lock implementation using real order bytes and wide minimum comparisons. The three historical models below remain unchanged.

## Public compiler replay

Run `./scripts/check.sh` with Rust 1.97.1, compiler `1f465296` and the checked-in Cargo lock. Six model tests and 224 differential-suite tests passed. The explicit exporter separately ran 187 paired scenarios. All 37 accepts and 150 rejections matched the historical rows after excluding only dynamic context hashes. The exporter records the public compiler pin and sets `NOT_PROVEN` and `production_equivalence_claim = false`. Its output stays under `target/ickb-candidates`. Scenario programs and complete model artifacts differ.

| Model | ELF bytes | ProofPlan entries | Strict findings | Code cell CKB |
| --- | ---: | ---: | ---: | ---: |
| Logic | 19,584 | 108 | 7 | 19,645 |
| Limit Order | 24,352 | 70 | 2 | 24,413 |
| Owned-Owner | 11,400 | 50 | 0 | 11,461 |

Code cell estimates assume one data-only ELF per Cell, an eight-byte capacity field, a Lock with a 32-byte code hash, one-byte hash type and 20-byte arguments, and no Type. They exclude fees, Type ID and any deployment reserve. The public sizes above are separate from the [historical compiler measurements](ICKB_MIGRATION.md), [raw observations](ickb-groups.tsv) and [replay transcript](ICKB_REPLAY.md). The public gate does not require the unpublished compiler checkout.

The original pin `f7bbf7fe` and `567e95c9` have identical contract and release trees. The [upstream check](../scripts/upstream.sh) compares release bytes and reprojects the TSV inputs. The 24 deposit cases check the exact result and both adjacent amounts, and the 28 order vectors check the wide value predicate. The legacy original's two failing unit tests are recorded in the historical review. No business rule has been changed to remove these failures.

## Acceptance boundary

Complete production entry coverage, owner authorization, the token layout, two order transitions and the deployment-bound package remain open. The matrix executes scenario programs separately from the three model ELFs.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. The [separate settlement](SETTLEMENT.md) checks a two-Lock ProtocolBundle. The [separate dual-mode review](ASSURANCE.md) uses a different compiler and reproduces the committed transaction from its own signed deployment. The [local node replay](SIGNED_NODE.md) covers signed order posting and token transfer around one permissionless match. The historical models have no corresponding signed node acceptance. No production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
