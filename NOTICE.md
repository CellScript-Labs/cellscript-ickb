# Attribution

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

iCKB is the work of Phroi and the iCKB contributors. See [the reference tree](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46) and the [author history](https://github.com/ickb/contracts/commits/567e95c96883b3daa69ba6ad41f89b4df4f1cd46). MIT, as recorded in the upstream LICENSE.

The three models `ickb_logic.cell`, `limit_order.cell` and `owned_owner.cell` are preserved from the [CellScript equivalence project](https://github.com/CellScript-Labs/cellscript-ickb-equivalence/tree/9120a799eec0636f863fc11617a6e5f37bae1505/ickb_specs). Its contributors include yosei-tsukifune, Tawan, Arthur and Arthur Zhang. Its full history and historical evidence remain at the original remote. The Rust benchmark harness derives from the [CellScript test suite](https://github.com/CellScript-Labs/CellScript/tree/1f465296582894c0269e890a6fd05c8f9fc1e1b8/tests) under its [MIT notice](licenses/CellScript-MIT). The numeric TSVs project public iCKB test vectors. See [iCKB's license](licenses/iCKB-MIT). Original binaries and fixture data are fetched from the historical repository and retain their respective terms.

The [standalone Logic implementation](src/logic.cell) adapts the archived conversion helper and follows the [iCKB Logic contract](https://github.com/ickb/contracts/tree/567e95c96883b3daa69ba6ad41f89b4df4f1cd46/scripts/contracts/ickb_logic). The upstream contract, vector generator and unmodified test suites remain under the [iCKB MIT notice](licenses/iCKB-MIT). The historical contributors and licensing boundaries above still apply.

The frozen release binaries are treated as foreign dependencies. The Rust script suite, DAO, secp256k1, xUDT, Molecule layouts and signed MetaPoint distances remain visible in the evidence.

The settlement test fetches the [MIT-licensed independent Nervina Lock](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/749ec034de136d75aa6e2eddb1cca2edf24408ca/NOTICE.md) and retains its notices in the checkout. The [original DEX contract](https://github.com/nervina-labs/ckb-dex-contract/tree/87ad26c74958bbc95d458df9133cdc32bfcd386d) belongs to Nervina Labs and contributors including dylan, Dylan Duan, cipher wang and zhangyaning. No upstream repository-wide license was identified. The comparison rebuilds it locally without distributing its source or binaries.

The local node runner adapts the [Nervina DEX receipt and signing harness](https://github.com/CellScript-Labs/cellscript-nervina-dex/tree/749ec034de136d75aa6e2eddb1cca2edf24408ca/node) by the CellScript Grand Translation Programme contributors, under the same [MIT license](LICENSE). It relies on the pinned Nervos CKB node and its integration test genesis scripts. Upstream executable bytes are omitted from the published receipts.
