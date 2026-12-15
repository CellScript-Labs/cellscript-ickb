use camino::Utf8Path;
use cellscript::CompileOptions;
use cellscript_artifact_checker::{CheckerBudgets, check_bundle};
use sha2::{Digest, Sha256};
use std::fs;

fn main() {
    for name in ["ickb_logic", "limit_order", "owned_owner", "match_order", "pair", "logic"] {
        let src = format!("src/{name}.cell");
        let file = Utf8Path::new("target/artifacts").join(format!("{name}.elf"));
        let opts =
            CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() };
        let program = if matches!(name, "match_order" | "logic") {
            let entry = match name {
                "match_order" => cellscript::CompileEntryScope::Lock("unlock".into()),
                _ => cellscript::CompileEntryScope::Action("verify".into()),
            };
            cellscript::compile_path_with_executable_surface_policy(
                src.as_str(),
                opts,
                Some(entry),
                cellscript::ExecutableSurfacePolicy::DenyFailClosed,
            )
        } else if name == "pair" {
            cellscript::compile_file_with_entry_action(src.as_str(), opts, "verify")
        } else {
            cellscript::compile_file(src.as_str(), opts)
        }
        .unwrap_or_else(|e| panic!("{src}: {e:?}"));
        program.write_to_path(&file).unwrap();
        let meta = program.default_metadata_path(&file);
        program.write_metadata_to_path(&meta).unwrap();
        let (record, map) = program.write_verified_artifact_sidecars(&file).unwrap().unwrap();
        let report = check_bundle(
            &fs::read(&file).unwrap(),
            &fs::read(meta).unwrap(),
            &fs::read(record).unwrap(),
            &fs::read(map).unwrap(),
            &CheckerBudgets::default(),
        )
        .unwrap();
        assert!(!report.semantic_equivalence_claimed);
        let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
        println!(
            "{name}   bytes={}   sha256={}   proof_records={}   strict_issues={}",
            program.artifact_bytes.len(),
            hex::encode(Sha256::digest(&program.artifact_bytes)),
            program.metadata.runtime.proof_plan.len(),
            strict.issue_count
        );
        if matches!(name, "pair" | "logic" | "match_order") {
            program.validate().unwrap();
            assert_eq!(strict.issue_count, 0, "{:?}", strict.issues);
        }
        for issue in strict.issues {
            println!("  {issue:?}");
        }
    }
}
