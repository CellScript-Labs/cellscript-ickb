# Settlement and frozen witness transport

The [Developer](signed-modes.json) and Architect admissions both recovered the **same 788 bytes** submitted to CKB for the mapped iCKB and Nervina DEX fill. The local node committed that fill using **100,559 cycles**. The separate witness transport test round-tripped **318 slots** across 127 vectors in both modes. It rejected 226 edits per mode, including edits inside 100 already signed fields.

## One real settlement

[The signed node trial](../failure-abi/signed.json) deployed the mapped Locks and original xUDT, posted orders, executed a joint fill and spent the acquired tokens. [The signed Recipe](signed-recipe.json) binds both entries to the actual posted outputs. The [review harness](../../composition/review/review.rs) rechecks input outpoints, deployment identities and the chain and genesis. Developer admission rebuilds the locked source modules. Architect admission verifies ELF, typed records, lowering evidence and source maps independently. The two reports have different assurance identities. The materialized transaction bytes must agree with each other and the committed transaction.

The [fixture Recipe](recipe.json) and [group measurements](modes.json) describe a separate controlled deployment. The synthetic and live transaction hashes differ. Swapping roles, duplicating a child or substituting the other mode's assurance hash must fail. The signed result is specific to the order and token profiles in [the comparison](../failure-abi/).

## Witness compatibility

The [inventory](inputs.json) records protocol-declared layouts from signed local test transactions. The [source index](sources.json) identifies receipt digests and implementation references. These are fresh runs and may have different deployment identities from the repositories' default snapshots. The 36 joint samples include three runs of the four combinations of the Spore and Co-Build Types. The 91 individual samples exclude setup.

| Origin | Vectors | Slots | Raw | Already sealed raw |
| --- | ---: | ---: | ---: | ---: |
| Bitcoin SPV | 14 | 38 | 24 | 0 |
| Co-Build | 10 | 30 | 30 | 18 |
| Fiber | 11 | 12 | 10 | 10 |
| iCKB | 6 | 10 | 0 | 0 |
| ML-DSA and Falcon | 12 | 36 | 18 | 0 |
| Nervina DEX | 6 | 10 | 4 | 0 |
| Perun | 6 | 14 | 4 | 0 |
| Quantum Resistant Lock | 4 | 12 | 6 | 0 |
| RGB++ | 16 | 24 | 4 | 0 |
| Spore | 6 | 12 | 6 | 0 |
| Joint Spore and Co-Build | 36 | 120 | 120 | 72 |

The [transport test](vectors.rs) selects the representation from the declaration. It decodes 92 standard WitnessArgs slots and binds 226 complete raw slots, including 50 zero-length slots. Each raw slot has a fixture-specific schema identity, a CKB Blake2b digest, one writer and a reader with a matching domain. The two settlement artifacts act as a serialization fixture for this test. Their fixture commitments confer no production schema authority. Both modes must reconstruct every byte in its original position. An edit changes the first byte of the recorded seal, the first payload byte for an unsealed nonempty slot, or appends one byte to an empty slot. Both admissions must reject the stale commitment.

This transport test does not submit a transaction, validate signatures on the fixture or authorize editing a seal before signing. An extra witness remains an extra witness. An empty slot remains an empty slot. A parseable payload remains raw when its declared owner requires that layout. A mutable signature range would require a distinct checked signing contract.

## Reproduction

Use [the project prerequisites](../../README.md), Node.js and a clean local checkout of [the compiler revision](compiler.rev). The compiler was unpublished at measurement time. The [translation pin](translation.rev) records the parent study. The ordinary CI workflow runs [the archive checks](../../tests/witness_transport.rs). The full local run rebuilds the settlement, replays the saved signed receipt and rechecks both modes.

Four RGB++ proof payloads are omitted. Supply the [upstream fixture](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/tests/fixtures/spv-proofs.json) from [the recorded revision](rgbpp.rev). The [restorer](restore.mjs) verifies the file and each reconstructed witness against SHA-256. The fixture belongs to the RGBPlusPlus authors and retains upstream terms. The repository contains the new [MIT](../../LICENSE) test harness and local test observations. See [the attribution notice](../../NOTICE.md).

```sh
research/witness-transport/replay.sh /path/to/CellScript /path/to/rgbpp/tests/fixtures/spv-proofs.json
```

The script compares deterministic reports with [the checked results](transport.json). Use the separate live command in the [Failure ABI study](../failure-abi/) for a new deployment with its own genesis, signed messages and transaction hashes.
