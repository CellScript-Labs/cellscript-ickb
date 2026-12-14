# Two admission modes on the order settlement

> This report describes the [earlier study](https://github.com/CellScript-Labs/cellscript-ickb/blob/002ac737fd2a6e98e5d38fb70c6b59ac122a12a5/docs/ASSURANCE.md). Use the [current measurements and test boundaries](DEFAULT_040.md) with the JSON files and programs in this checkout.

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

Duplicate children fail planning. Reversing the two children fails both bundle checks. Using the independent materializer on a compiled report, or supplying a different admission digest, fails. Both products reproduce the exact bytes verified by the three Script groups. This is one shared execution result. The original xUDT remains external. The synthetic fixture has no signing or chain inclusion step. The second experiment below binds both modes to a committed settlement.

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

## Replay a committed settlement

The [separate signed run](../composition/review/signed.json) used the same development compiler, the [pinned integration node](SIGNED_NODE.md) and the unchanged xUDT. Two parties signed the joint posting. The permissionless match committed, then the recipient signed a spend of the transferred tokens. The two admission modes independently reproduced the exact bytes of that committed match after inclusion.

| Field | Observed value |
| --- | --- |
| CKB | 0.207.0 at `f7fa4436`, disposable `ckb_integration_test` |
| Transaction hash | `0xb75629e18e740f0df189574d7fef59224d705863d70eb834792429d0a355f608` |
| Serialized SHA-256 | `ac7ae8790e6e2fae00e3cc742f82f2ec1df07a750c736c5616b39f313b2b574d` |
| Size and fee | 788 bytes and 0 shannons |
| Whole settlement cycles | Original 128,581 and translated 101,799 |

The [admission record](../composition/review/signed-modes.json) identifies the deployment, posting, network, digest and both assurance levels. Only the whole-transaction cycles come from the node. Its `fixture_groups` are the independently measured Script groups in the earlier controlled VM test.

Use the [node prerequisites](SIGNED_NODE.md#reproduction) and an independent compiler checkout. Both commands build the pinned Nervina reference. The first uses saved receipts and needs no node. The second runs a fresh node with new keys and uses `CKB_BIN` if set.

```bash
./scripts/review-signed.sh /absolute/path/to/independent/compiler --saved
./scripts/review-signed.sh /absolute/path/to/independent/compiler --live
```

The [runner](../scripts/review-signed.sh) verifies the synthetic review against the frozen results first. It builds the node harness with the [review lock](../composition/review/node.lock). In the isolated copy, the translated program hashes and group costs come from the verified 3ebcd53b fixture. Original program expectations remain pinned to the public matrix. The public compiler's DEX has different bytes, so the two sets of signatures, outpoints and expected costs cannot be interchanged.

The receipt test recovers all six signers across both runs, checks eight transaction hashes, checks twelve failed dry runs, revalidates the signed posting and token spend, then reconstructs the ProtocolBundle input and settlement. The live command compares these two files with those generated at submission time. Each assurance mode resolves the actual chain and genesis, freezes both packages and checks their deployed bytes. The [deployment-specific Recipe](../composition/review/signed-recipe.json) binds the actual posted Locks, input positions, successor and payment. The [review](../composition/review/review.rs) checks the deployment OutPoints, posting OutPoints, execution order and zero fee, rejects duplicate or reversed children, and requires both materializers to match the entire transaction.

Offline verification establishes consistency of the receipt. A fresh local run tests inclusion. This is a signed order flow with a test xUDT, a marker for the absolute master and an external token verifier. These observations do not extend to DAO deposit, receipt mint, order creation under the upstream master Type, withdrawal maturity, redemption or a public network.
