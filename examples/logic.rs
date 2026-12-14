// SPDX-License-Identifier: MIT
//! Build Logic variants and bind their deployed identities to the upstream test inventory.
use camino::Utf8Path;
use cellscript::{CompileEntryScope, CompileMetadata, CompileOptions, CompilerDiagnostics, ExecutableSurfacePolicy, OptimizationPass};
use cellscript_artifact_checker::{CheckerBudgets, check_bundle};
use ckb_testtool::ckb_types::{bytes::Bytes, core::ScriptHashType, packed, prelude::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

const ROOT: &str = "tests/benchmarks/ickb_diff/original_binaries";

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn data1(elf: &[u8], args: Bytes) -> packed::Script {
    packed::Script::new_builder()
        .code_hash(packed::CellOutput::calc_data_hash(&Bytes::copy_from_slice(elf)))
        .hash_type(ScriptHashType::Data1)
        .args(args.pack())
        .build()
}

fn deployment(elf: &[u8], xudt: &[u8]) -> Value {
    let logic = data1(elf, Bytes::new());
    let mut args = logic.calc_script_hash().as_slice().to_vec();
    args.extend_from_slice(&[0, 0, 0, 128]);
    let token = data1(xudt, Bytes::from(args));
    json!({
        "elf_sha256": sha(elf), "elf_bytes": elf.len(),
        "ckb_data_hash": hex::encode(logic.code_hash().as_slice()),
        "logic_script_hash": hex::encode(logic.calc_script_hash().as_slice()),
        "xudt_code_hash": hex::encode(token.code_hash().as_slice()),
        "xudt_args": hex::encode(token.args().raw_data()),
        "xudt_script_hash": hex::encode(token.calc_script_hash().as_slice())
    })
}

fn compile(file: &Utf8Path, diagnostics: CompilerDiagnostics) -> CompileMetadata {
    let program = cellscript::compile_path_with_executable_surface_policy(
        "src/logic.cell",
        CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), diagnostics, ..Default::default() },
        Some(CompileEntryScope::Action("verify".into())),
        ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    program.validate().unwrap();
    program.write_to_path(file).unwrap();
    let meta = program.default_metadata_path(file);
    program.write_metadata_to_path(&meta).unwrap();
    let (record, map) = program.write_verified_artifact_sidecars(file).unwrap().unwrap();
    let report = check_bundle(
        &fs::read(file).unwrap(),
        &fs::read(meta).unwrap(),
        &fs::read(record).unwrap(),
        &fs::read(map).unwrap(),
        &CheckerBudgets::default(),
    )
    .unwrap();
    assert!(!report.semantic_equivalence_claimed);
    let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
    assert_eq!(strict.issue_count, 0, "{:?}", strict.issues);
    assert_eq!(program.metadata.actions.len(), 1);
    assert_eq!(program.metadata.actions[0].name, "verify");
    program.metadata
}

// Inlining moves checks to their callers. Keep the full plan digest for each variant,
// and separately compare the distinct runtime capabilities across both programs.
fn proof_inventory(meta: &CompileMetadata) -> (Value, BTreeSet<String>) {
    let plan = &meta.runtime.proof_plan;
    let mut locations = BTreeMap::<_, usize>::new();
    let mut capabilities = BTreeSet::new();
    assert_eq!(plan.iter().filter(|record| record.category == "failure-abi").count(), 2);
    for record in plan {
        assert!(record.on_chain_checked);
        if record.category == "failure-abi" {
            assert_eq!(record.status, "checked");
            assert_eq!(record.feature, "ickb::logic::HeaderError::Missing");
            assert!(record.on_chain_checked_obligations.iter().any(|o| o == "nonzero-terminal-exit:2"));
        } else {
            assert_eq!(record.status, "ckb-runtime");
        }
        assert_eq!(record.codegen_coverage_status, "covered");
        *locations.entry(format!("{}/{}", record.origin, record.scope)).or_default() += 1;
        let mut item = serde_json::to_value(record).unwrap();
        // Inlining renumbers proof records. Retain the source span, condition, error and exit.
        if record.category == "failure-abi" {
            let name = item["name"].as_str().unwrap();
            let ordinal = name.strip_prefix("verify#failure-").unwrap().strip_suffix("-ickb::logic::HeaderError::Missing=2").unwrap();
            ordinal.parse::<usize>().unwrap();
            item.as_object_mut().unwrap().remove("name");
        }
        for field in ["origin", "scope", "reads", "coverage"] {
            item.as_object_mut().unwrap().remove(field).unwrap();
        }
        capabilities.insert(item.to_string());
    }
    let summary = json!({
        "record_count": plan.len(), "records_by_origin_and_scope": locations,
        "proof_plan_sha256":sha(&serde_json::to_vec(plan).unwrap()),
        "capability_count":capabilities.len(), "strict_issues":0
    });
    (summary, capabilities)
}

fn main() {
    let dir = std::env::args().nth(1).expect("Pass an empty output directory");
    let root = Utf8Path::new(&dir);
    let reference = Utf8Path::new(ROOT);
    let xudt = fs::read(reference.join("xudt")).unwrap();
    let mut variants = BTreeMap::new();
    let mut capabilities = None;
    let mut effects = None;
    for variant in ["reference", "default", "no-inline"] {
        let staged = root.join(variant).join("build/debug");
        fs::create_dir_all(&staged).unwrap();
        let file = staged.join("ickb_logic");
        for name in ["xudt", "owned_owner", "limit_order"] {
            fs::copy(reference.join(name), staged.join(name)).unwrap();
        }
        let mut info = json!({});
        if variant == "reference" {
            fs::copy(reference.join("ickb_logic"), &file).unwrap();
        } else {
            let mut options = CompilerDiagnostics::default();
            if variant == "no-inline" {
                options = options.without(OptimizationPass::Inlining);
            }
            let meta = compile(&file, options);
            let (proof, inventory) = proof_inventory(&meta);
            let effect = serde_json::to_value(&meta.actions[0].effects).unwrap();
            assert_eq!(inventory.len(), 37);
            assert_eq!(effect["context_reads"].as_array().unwrap().len(), 14);
            if let Some(previous) = &capabilities {
                assert_eq!(previous, &inventory);
            }
            if let Some(previous) = &effects {
                assert_eq!(previous, &effect);
            }
            effects = Some(effect);
            capabilities = Some(inventory);
            info["proof"] = proof;
        }
        info["deployment"] = deployment(&fs::read(file).unwrap(), &xudt);
        variants.insert(variant, info);
    }
    let report = json!({
        "compiler": include_str!("../compiler.rev").trim(),
        "upstream": include_str!("../upstream.rev").trim(),
        "source_sha256":sha(&fs::read("src/logic.cell").unwrap()),
        "effects":effects.unwrap(), "variants":variants
    });
    fs::write(root.join("build.json"), serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
}
