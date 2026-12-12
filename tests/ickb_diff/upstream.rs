//! Arithmetic checks against ickb/contracts 567e95c96883b3daa69ba6ad41f89b4df4f1cd46.
//! See the migration report for the exact scripts/vector-gen projections. These
//! probes do not add transaction claims to the historical matrix.
use super::{build_simple_fixture, execute_cellscript_script, Bytes, Utf8PathBuf};
use cellscript::{
    compile_file_with_entry_action, runtime_errors::CellScriptRuntimeError, CompileOptions, CompileResult, EntryWitnessArg,
};
use ckb_testtool::ckb_types::{packed, prelude::*};

fn compile_probe(spec: &str, probe: &str) -> CompileResult {
    let directory = tempfile::tempdir().unwrap();
    let path = Utf8PathBuf::from_path_buf(directory.path().join(spec)).unwrap();
    let model = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src").join(spec);
    // Append a test entry to a private copy so the model helpers and constants
    // come directly from the pinned source.
    std::fs::write(&path, std::fs::read_to_string(model).unwrap() + probe).unwrap();
    let compiled = compile_file_with_entry_action(
        &path,
        CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "check_vector",
    )
    .unwrap();
    compiled.validate().unwrap();
    compiled
}

fn check_vector<const N: usize>(compiled: &CompileResult, input: [u128; N], exit: i64) {
    let entry = compiled.metadata.actions.iter().find(|a| a.name == "check_vector").unwrap();
    let payload = entry.entry_witness_args(&input.map(EntryWitnessArg::U128)).unwrap();
    let mut fixture = build_simple_fixture(Bytes::new(), 1, 1);
    fixture.witnesses = vec![packed::WitnessArgs::new_builder().input_type(Some(Bytes::from(payload)).pack()).build().as_bytes()];
    let run = execute_cellscript_script(&compiled.artifact_bytes, &fixture);
    assert_eq!(run.exit_code, exit, "{input:?}: {run:?}");
}

fn numbers<const N: usize>(row: &str) -> [u128; N] {
    row.split('\t').map(|value| value.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap()
}

#[test]
fn deposit_conversion_matches_upstream_vectors_in_ckb_vm() {
    let compiled = compile_probe(
        "ickb_logic.cell",
        r#"
action check_vector(witness amount: u128, witness rate: u128, witness expected: u128) {
    require discounted_ickb_value(amount, rate) == expected;
}
"#,
    );
    let vectors = include_str!("deposit_vectors.tsv");
    assert_eq!(vectors.lines().count(), 24);
    for row in vectors.lines() {
        let [rate, amount, expected] = numbers(row);
        check_vector(&compiled, [amount, rate, expected], 0);
        for wrong in [expected - 1, expected + 1] {
            check_vector(&compiled, [amount, rate, wrong], CellScriptRuntimeError::AssertionFailed as i64);
        }
    }
}

#[test]
fn limit_order_product_sums_match_upstream_value_checks_in_ckb_vm() {
    let compiled = compile_probe(
        "limit_order.cell",
        r#"
action check_vector(witness old_ckb: u128, witness old_udt: u128, witness new_ckb: u128,
                    witness new_udt: u128, witness ckb_mul: u128, witness udt_mul: u128) {
    require valid_ratio(ckb_mul, udt_mul);
    c256::require_sum2_products_lte(old_ckb, ckb_mul, old_udt, udt_mul,
                                   new_ckb, ckb_mul, new_udt, udt_mul);
}
"#,
    );
    let vectors = include_str!("order_value_vectors.tsv");
    assert_eq!(vectors.lines().count(), 28);
    for row in vectors.lines() {
        let (args, verdict) = row.rsplit_once('\t').unwrap();
        // Upstream tests value before the minimum fill. InsufficientMatch
        // therefore passes this predicate while the transaction still fails.
        let exit = match verdict {
            "ok" | "InsufficientMatch" => 0,
            "DecreasingValue" => CellScriptRuntimeError::AggregateAmountMismatch as i64,
            _ => panic!("unexpected upstream verdict: {verdict}"),
        };
        check_vector(&compiled, numbers::<6>(args), exit);
    }
}
