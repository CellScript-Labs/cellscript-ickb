# iCKB in CellScript

[Earlier signed replay on 0.40](research/checked-v17/) covers 3 entries and 182 proof records in each admission mode. Both modes passed 23 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[Current 0.40 build and evidence](docs/DEFAULT_040.md)** · All 228 native pairs match the reference numeric exit. The [dual-role SDK replay](research/logic-admission/dual/) binds the signed deposit, conversion and withdrawal request in both modes. [Historical experiments](research/baseline/) use their original inputs.

**[One creation header read](research/optional-rate/)** · The signed trial retains exit 2 for missing headers and saves 468 cycles on conversion and 472 on withdrawal over the two-read guard. The ELF grows by 80 bytes and observed stack use by 64 bytes.

**[Missing deposit headers in both Logic roles](research/input-headers/)** · The revised translation returns the original exit 2 for both receipt conversion and withdrawal. The measured cost is 629 additional cycles on each successful path.

**[Dual-role Logic on four fresh chains](research/logic-admission/pc-relative/)** · The corrected independent checker admits the rebuilt Logic artifact. Two Rust and CellScript pairs reproduce the signed lifecycle through withdrawal request.

**[Candidate evidence and source identity](research/candidate/)** · Rebuild the 187 pairs from a clean checkout, a modified tree and source archives. The historical production reference stays pinned.

**[Reviewing a new benchmark matrix](research/v16-candidate/#rehearsing-a-matrix-change)** · All 187 differential cases matched the candidate. Two production claim checks rejected it.

**[Receipt failure ordering across compiler versions](research/receipt-order/)** · 187 stable decisions and two changes of first failing Type group. Each individual group retains its numeric exit.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**Experimental research.** Three migrated models, 187 historical pairs, 31 native order pairs and 48 native Owned-Owner pairs. Seven Logic and two Limit Order proof obligations remain open on the historical models. Do not use these artifacts to control funds.

**[Native iCKB Logic](docs/LOGIC.md)** · The new implementation covers actual DAO deposits, receipts and xUDT accounting. It matches all 136 primary verdicts, 11 boundary verdicts and two combined DAO outcomes. The [current upstream suite](docs/logic-upstream.json) retains only the release data hash difference for each Logic replacement. The [original two tests](docs/LOGIC_LEGACY.md) fail on the reference and both replacements.

[Signed Logic on a pinned local CKB node](docs/SIGNED_LOGIC.md) covers deposits, header-backed receipt conversion, xUDT transfers, withdrawal requests and [redemption after 180 epochs](docs/SIGNED_LOGIC.md#full-dao-maturity-on-the-original-integration-spec). Full maturity runs cover [Data2 Logic](docs/SIGNED_LOGIC.md#full-maturity-with-data2-logic) and a separate Data1 control outside the native VM 2 profile. The [original admission trial](research/logic-admission/) reproduced deposit and conversion under Data2 and rejected the Logic Lock. The [explicit dual-role trial](research/logic-admission/dual/) reproduces all three signed Logic transactions including the withdrawal request in both assurance modes. Its new issuer has a different identity. [Seven implementation variants](research/logic-cache/) quantify the cost of matching deposits and receipts.

**[0.40 Failure ABI experiment](research/failure-abi/)** · 79/79 paired verdicts and numeric exits agree, including 52 rejections. The public baseline below remains pinned for independent reproduction.

[Dual-mode settlement and witness transport](research/witness-transport/) covers one committed 788-byte fill and 318 frozen witness slots from the ten-project study.

[Function stack study](research/function-frames/) · The same iCKB Owned-Owner source uses 4,384 peak stack bytes on the development candidate, down from 7,504 on the control. All 48 primary exits agree.

| Reference | Identity |
| --- | --- |
| Original project | [ickb/contracts](https://github.com/ickb/contracts) at [`567e95c96883b3daa69ba6ad41f89b4df4f1cd46`](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46) |
| Original authors | Phroi and the iCKB contributors · [Full upstream history](https://github.com/ickb/contracts/commits/567e95c96883b3daa69ba6ad41f89b4df4f1cd46) |
| Upstream license | MIT, as recorded in the upstream LICENSE |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

[Public historical replay](docs/HISTORY.md) reproduces 38 group measurements on 37 successful cases with the public compiler pin. Run `./scripts/history.sh` to repeat them and compare the release, closure and both archive snapshots.

[Owned-Owner](docs/PAIR.md) uses one [program](src/pair.cell) for both Lock and Type. It matches all 48 local pairs with unmodified reference and DAO binaries. All 53 upstream Owned-Owner tests pass. The [whole replacement suite](docs/pair-upstream.tsv) retains two failures involving deployment identity and a Rust allocator limit.

[Signed orders on CKB 0.207.0](docs/SIGNED_NODE.md) cover joint posting, atomic settlement and a signed transfer of the received test tokens. The two replacement Locks settle through a ProtocolBundle bound to the local deployment. Run `./scripts/node.sh` with the linked prerequisites.

[Developer and Architect review](docs/ASSURANCE.md) reconstructs the 788-byte settlement on both a fixture and a separately signed local deployment. That historical Recipe replay needs compiler 3ebcd53b. The default build uses [compiler.rev](compiler.rev).

[Atomic settlement with Nervina DEX](docs/SETTLEMENT.md) binds two independently checked Locks in a ProtocolBundle and runs them with the pinned xUDT Type. The comparison includes both original programs and both single replacements.

[Limit Order Lock and Type](src/match_order.cell) · [58 upstream tests in both configurations](docs/limit-upstream.tsv) · [31 paired matches](docs/match.json) · [0.17 migration study](docs/ICKB_MIGRATION.md)

The migration retains the Logic, Limit Order and Owned-Owner models and the existing double-sided transaction experiments. Receipt conversion and the order value predicate also run against the latest upstream vectors.

[CellScript source](src) · [Original entry](https://github.com/ickb/contracts/blob/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic/src/entry.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

The three historical model ELFs and the 187-case scenario matrix are separate from the native programs. The original xUDT, DAO and wallet authorization scripts remain independent dependencies. The two deployments use distinct identities. Production equivalence remains unproven.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, a C toolchain and standard build tools, plus jq. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The ignored exporter runs explicitly and compares a fresh unapproved candidate against the preserved matrix. See [handover notes](docs/HANDOVER.md) before changing a pin.

For a separate cross-check against the original release bytes, vector generator and pinned upstream test suite, also install Rust 1.95.0 and run `./scripts/upstream.sh`. This leaves the upstream sources unmodified. The [Logic comparison](docs/LOGIC.md) runs with the same tools via `./scripts/logic-upstream.sh`. The additional `./scripts/pair-upstream.sh` runs the [replacement experiment](docs/PAIR.md#upstream-replay) and returns a failing status for the two open differences.
