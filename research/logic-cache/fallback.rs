// SPDX-License-Identifier: MIT
// Appended only to the disposable copy of tests/logic.rs by replay.mjs.
#[test]
fn receipt_fallback() {
    let (compiled, _, _) = profile();
    let mut rows = vec![];
    for wrong in [false, true] {
        let mut outputs = (0..33).map(|i| deposit(MIN + i)).collect::<Vec<_>>();
        for i in 0..33 {
            // Shuffling avoids both ordered paths. A paired +-1 preserves the sum.
            let key = match (wrong, i * 5 % 33) {
                (true, 4) => 5,
                (true, 7) => 6,
                (_, key) => key,
            };
            outputs.push(receipt(1, MIN + key));
        }
        let exit = if wrong { 10 } else { 0 };
        let fixture = case("outside-dao", vec![], outputs, exit);
        let run = |elf: &[u8]| {
            let (ctx, tx, logic, dao, normalized) = build(elf, &fixture);
            assert_eq!(tx.outputs().len(), 67);
            let measure = |script: &packed::Script, program: &[u8], expected: i8| {
                let result = cost_trace::measure(&ctx, &tx, script, ScriptGroupType::Type, 100_000_000);
                assert_eq!(result.status, "measured", "{:?}", result.unavailable_reason);
                assert_eq!(result.exit_code, Some(expected));
                let [vm] = result.vms.as_slice() else { panic!("expected one VM") };
                assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(program)));
                result.authoritative_cycles.unwrap()
            };
            let group_cycles = measure(&logic, elf, exit);
            measure(&dao, DAO, -18);
            assert!(ctx.verify_tx(&tx, 100_000_000).is_err());
            (normalized, group_cycles)
        };
        let (reference, upstream) = run(LOGIC);
        let (translated, cellscript) = run(&compiled);
        assert_eq!(reference, translated);
        let hash = hex::encode(Sha256::digest(serde_json::to_vec(&reference).unwrap()));
        rows.push(json!({"fixture_sha256":hash, "logic_exit":exit, "dao_exit":-18,
                         "upstream_cycles":upstream, "cellscript_cycles":cellscript}));
    }
    fs::write("target/fallback.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
}
