use camino::Utf8PathBuf;
use cellscript::{
    compile_file, ir::EffectFacts, CompileMetadata, CompileOptions, CompilerDiagnostics, EvidenceTier, OptimizationPass,
};
use cellscript_artifact_checker::effect_facts::{ContextAccess, ContextRead, ContextSource};
use serde_json::Value;
use std::collections::BTreeSet;

#[path = "support/ickb_model.rs"]
mod ickb_model;

use ickb_model::{evaluate_fixture, verify_fixture_root, NEGATIVE_FIXTURES, POSITIVE_FIXTURES};

#[test]
fn ickb_benchmark_specs_compile_and_expose_expected_entries() {
    let cases = [
        (
            "ickb_logic.cell",
            ["deposit_phase_1", "mint_from_receipt", "transfer_ickb", "request_withdrawal", "redeem_mature"].as_slice(),
        ),
        ("limit_order.cell", ["mint_order", "fulfill_ckb_to_udt", "fulfill_udt_to_ckb", "cancel_order"].as_slice()),
        ("owned_owner.cell", ["mint_owned_owner", "melt_owned_owner"].as_slice()),
    ];

    for (file, actions) in cases {
        let result = compile_file(
            spec_path(file),
            CompileOptions {
                target: Some("riscv64-asm".to_string()),
                target_profile: Some("ckb".to_string()),
                ..CompileOptions::default()
            },
        )
        .unwrap_or_else(|err| panic!("{file} should compile: {}", err.message));
        let assembly = std::str::from_utf8(&result.artifact_bytes).expect("assembly utf-8");
        assert!(assembly.contains(".section .text"), "{file} emitted no text section");
        assert!(
            assembly.contains(".global __ckb_require_current_script_args_empty"),
            "{file} should lower current-script empty-args entry guard:\n{assembly}"
        );

        let emitted_actions = result.metadata.actions.iter().map(|action| action.name.as_str()).collect::<BTreeSet<_>>();
        for action in actions {
            assert!(emitted_actions.contains(action), "{file} missing action {action}: {emitted_actions:?}");
            assert!(assembly.contains(&format!(".global {action}")), "{file} missing global symbol for {action}");
        }
        if file == "limit_order.cell" {
            assert!(
                assembly.contains(".global __ckb_require_lock_type_metapoint_pairs"),
                "limit order mint path should lower lock-only order/type-only master cardinality:\n{assembly}"
            );
            assert!(
                assembly.contains(".global __ckb_require_lock_type_metapoint_pairs_from_i32_data"),
                "limit order mint path should lower data-driven master-distance cardinality:\n{assembly}"
            );
            assert!(
                assembly.contains(".global __ckb_require_lock_match_master_out_point_pairs_from_data"),
                "limit order match path should lower absolute master OutPoint cardinality:\n{assembly}"
            );
        }
        if file == "ickb_logic.cell" {
            assert!(
                assembly.contains(".global __xudt_require_group_amount_minted")
                    && assembly.contains(".global __xudt_require_group_amount_burned")
                    && assembly.contains(".global __ckb_require_cell_type_script_hash_type"),
                "iCKB logic benchmark should only use protocol-neutral runtime helpers in core codegen:\n{assembly}"
            );
            assert!(
                !assembly.contains("__dao_require_output_deposit_receipt_pairs")
                    && !assembly.contains("__dao_require_input_receipt_data"),
                "iCKB-specific receipt/deposit helpers must stay out of the generic compiler surface:\n{assembly}"
            );
        }
        if file == "owned_owner.cell" {
            assert!(
                assembly.contains(".global __ckb_require_type_lock_metapoint_pairs_from_i32_data")
                    && assembly.contains(".global __ckb_require_type_lock_metapoint_pairs_from_i32_data_filtered")
                    && assembly.contains(".global __dao_has_dao_type")
                    && assembly.contains(".global __dao_is_withdrawal_request_data")
                    && !assembly.contains("__dao_require_type_lock_withdrawal_metapoint_pairs_from_i32_data"),
                "owned-owner benchmark must compose protocol-neutral helpers, not expose an iCKB-specific combined helper:\n{assembly}"
            );
        }
    }
}

fn checked_model(file: &str, diagnostics: CompilerDiagnostics) -> CompileMetadata {
    let result = compile_file(
        spec_path(file),
        CompileOptions {
            target: Some("riscv64-elf".into()),
            target_profile: Some("ckb".into()),
            diagnostics,
            ..CompileOptions::default()
        },
    )
    .unwrap_or_else(|error| panic!("{file} ({diagnostics}): {error}"));
    assert!(result.verified_lowering_record.is_some() && result.source_artifact_map.is_some());
    result.validate().unwrap_or_else(|error| panic!("{file} ({diagnostics}): {error}"));
    eprintln!("{file} ({diagnostics}) ELF bytes: {}", result.artifact_bytes.len());
    result.metadata
}

fn entry_effects(metadata: &CompileMetadata) -> Vec<(&str, &EffectFacts)> {
    metadata
        .actions
        .iter()
        .map(|action| (action.name.as_str(), &action.effects))
        .chain(metadata.locks.iter().map(|lock| (lock.name.as_str(), &lock.effects)))
        .collect()
}

#[test]
fn ickb_model_elfs_preserve_effects_and_proof_boundaries_across_inlining() {
    // The transaction replay target compiles separate, scenario-specific
    // programs. Its verdicts cannot discharge the full models' obligations.
    let cases = [
        ("ickb_logic.cell", "mint_from_receipt", ContextSource::HeaderDep, ContextAccess::Header, 7),
        ("limit_order.cell", "fulfill_ckb_to_udt", ContextSource::Input, ContextAccess::OutPoint, 2),
        ("owned_owner.cell", "mint_owned_owner", ContextSource::Output, ContextAccess::RoleSelection, 0),
    ];
    for (file, entry, source, access, unresolved) in cases {
        let standard = CompilerDiagnostics::default();
        let model = checked_model(file, standard);
        let reference = checked_model(file, standard.without(OptimizationPass::Inlining));
        assert_eq!(entry_effects(&model), entry_effects(&reference), "{file}");
        let action = model.actions.iter().find(|a| a.name == entry).unwrap();
        assert!(action.effects.context_reads().contains(&ContextRead { source, access }), "{file} {entry}");
        assert_eq!(model.runtime.proof_plan, reference.runtime.proof_plan, "{file}");

        let strict = cellscript::proof_plan::soundness::check_metadata(&model, true);
        assert_eq!(strict.issue_count, unresolved, "{file}: {:?}", strict.issues);
        assert!(strict.issues.iter().all(|issue| issue.code == "PP0150"));
        let helpers: BTreeSet<_> = model
            .runtime
            .proof_plan
            .iter()
            .filter(|p| p.evidence_tier == EvidenceTier::RuntimeHelperRequired)
            .map(|p| (p.origin.as_str(), p.name.as_str()))
            .collect();
        let expected = match file {
            "ickb_logic.cell" => BTreeSet::from([("action:mint_from_receipt", "resource-conservation:IckbToken")]),
            "limit_order.cell" => BTreeSet::from([
                ("action:fulfill_ckb_to_udt", "resource-conservation:LimitOrder"),
                ("action:fulfill_udt_to_ckb", "resource-conservation:LimitOrder"),
            ]),
            "owned_owner.cell" => BTreeSet::new(),
            _ => unreachable!(),
        };
        assert_eq!(helpers, expected, "{file}");
        if file == "ickb_logic.cell" {
            // The 48-byte model token cannot use the raw 16-byte xUDT group helper.
            let aggregates = model.runtime.proof_plan.iter().filter(|p| p.origin.starts_with("invariant:")).collect::<Vec<_>>();
            assert_eq!(aggregates.len(), 6);
            assert!(aggregates.iter().all(|p| !p.on_chain_checked && p.evidence_tier == EvidenceTier::MetadataOnly));
        }
    }
}

#[test]
fn ickb_positive_fixtures_pass_model_verifier() {
    for fixture_name in POSITIVE_FIXTURES {
        let fixture = read_fixture("ickb_positive", fixture_name);
        assert_eq!(fixture["expected"], "pass", "{fixture_name}");
        evaluate_fixture(&fixture).unwrap_or_else(|reason| panic!("{fixture_name} should pass, failed with {reason}"));
        assert_eq!(fixture["model_level_only"], true, "{fixture_name} must be labelled honestly");
    }
}

#[test]
fn ickb_fixture_root_model_report_is_test_only() {
    let root = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("benchmarks");
    let report = verify_fixture_root(root.as_std_path());
    assert_eq!(report["status"], "ok");
    assert_eq!(report["execution_level"], "MODEL");
    assert_eq!(report["ckb_vm_execution"], false);
    assert_eq!(report["positive_fixture_count"], 6);
    assert_eq!(report["negative_fixture_count"], 18);
}

#[test]
fn ickb_negative_fixtures_fail_for_expected_invariant() {
    for fixture_name in NEGATIVE_FIXTURES {
        let fixture = read_fixture("ickb_negative", fixture_name);
        assert_eq!(fixture["expected"], "fail", "{fixture_name}");
        let expected_reason = fixture["expected_reason"].as_str().expect("expected_reason");
        let actual_reason = evaluate_fixture(&fixture).expect_err("negative fixture should fail");
        assert_eq!(actual_reason, expected_reason, "{fixture_name}");
        assert_eq!(fixture["model_level_only"], true, "{fixture_name} must be labelled honestly");
    }
}

#[test]
fn ickb_diff_matrix_is_proven_and_consistent_with_retired_model_fixtures() {
    let matrix = read_fixture("ickb_diff", "matrix.json");
    assert_eq!(matrix["schema"], "cellscript-ickb-diff-matrix-v1");
    assert_eq!(matrix["mode"], "EXECUTED_CKB_VM_DIFF");
    assert_eq!(matrix["equivalence_status"], "PROVEN");
    assert_eq!(matrix["production_equivalence_claim"], true);
    assert!(matrix["equivalence_evidence"].is_object());
    let rows = matrix["rows"].as_array().expect("rows");
    assert!(
        rows.iter().all(|row| row["evidence_level"].as_str() == Some("DIFFERENTIAL_CKB_VM_EXECUTED")),
        "selected equivalence rows must all carry executed differential CKB VM evidence"
    );
    let model_rows: Vec<_> = rows.iter().filter(|row| row["evidence_level"].as_str() == Some("MODEL")).collect();
    assert!(model_rows.is_empty(), "active matrix must not retain legacy model rows: {model_rows:#?}");
    assert!(
        rows.iter().all(|row| !row["result"].as_str().is_some_and(|result| result.starts_with("model-"))),
        "active matrix must not retain model-* result rows"
    );

    let remaining_blockers = matrix["remaining_model_blockers"].as_array().expect("remaining_model_blockers");
    assert!(remaining_blockers.is_empty(), "remaining_model_blockers should mirror zero active MODEL rows");

    let active_assumptions = matrix["non_executable_model_assumptions"].as_array().expect("non_executable_model_assumptions");
    assert!(active_assumptions.is_empty(), "production matrix must not retain active non-executable assumptions");
    let assumptions = matrix["retired_model_assumptions"].as_array().expect("retired_model_assumptions");
    let assumption_scenarios =
        assumptions.iter().map(|row| row["scenario"].as_str().expect("assumption scenario")).collect::<BTreeSet<_>>();
    assert_eq!(
        assumption_scenarios,
        BTreeSet::from(["duplicate receipt", "wrong owner", "immature redeem"]),
        "retired non-executable model assumptions should remain explicit audit notes"
    );
    for assumption in assumptions {
        assert_eq!(assumption["evidence_level"], "NON_EXECUTABLE_MODEL_ASSUMPTION", "{assumption:#?}");
        assert_eq!(assumption["ckb_vm_execution"], false, "{assumption:#?}");
        assert!(assumption["reason"].as_str().is_some_and(|reason| !reason.is_empty()), "{assumption:#?}");
        let replacement = assumption["replacement_evidence"].as_str().expect("replacement evidence");
        let replacement_row = rows
            .iter()
            .find(|row| row["scenario"].as_str() == Some(replacement))
            .unwrap_or_else(|| panic!("missing replacement evidence row {replacement}"));
        assert_eq!(replacement_row["evidence_level"], "DIFFERENTIAL_CKB_VM_EXECUTED", "{replacement}");
        assert_eq!(replacement_row["full_differential"], true, "{replacement}");
    }

    let supporting = matrix["supporting_evidence"].as_array().expect("supporting_evidence");
    assert!(!supporting.is_empty(), "one-sided harness/original evidence should remain as supporting evidence");
    assert!(
        supporting.iter().all(|row| row["full_differential"].as_bool() == Some(false)),
        "supporting evidence must not be counted as full differential rows"
    );
}

fn spec_path(file: &str) -> Utf8PathBuf {
    Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src").join(file)
}

fn read_fixture(dir: &str, file: &str) -> Value {
    let path = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("benchmarks").join(dir).join(file);
    let content = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
    serde_json::from_str(&content).unwrap_or_else(|err| panic!("failed to parse {path}: {err}"))
}
