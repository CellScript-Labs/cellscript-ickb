//! Optional compatibility check for a separate compiler checkout.
#[path = "settlement.rs"]
mod settlement;
use cellscript::{
    package::{
        Lockfile, PackageManager, ResolutionOptions,
        frozen_interface::{EntrySelection, compile_module, compile_ordinary_module},
    },
    protocol_bundle::{
        check_compiled_protocol_bundle_file, check_protocol_bundle_file,
        recipe::{Recipe, RecipeRole},
    },
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn freeze(path: &Path, genesis: &str) {
    let original = fs::read_to_string(path.join("Cell.toml")).unwrap();
    fs::write(
        path.join("Cell.toml"),
        format!("{original}\n[environments.dev]\nchain_id = \"ckb-local-fixture\"\ngenesis_hash = \"{genesis}\"\n"),
    )
    .unwrap();
    let mut manager = PackageManager::new(path);
    let manifest = manager.read_manifest().unwrap();
    let resolution = ResolutionOptions { environment: Some("dev".into()), offline: true, ..Default::default() };
    manager.resolve_dependencies_with_options(&resolution).unwrap();
    let mut lock = Lockfile::new();
    lock.package.source_hash = Some(cellscript::package::registry::compute_source_hash(path).unwrap());
    lock.merge_resolution(&manager, &manifest, &resolution).unwrap();
    lock.write_to_root(path).unwrap();
}

#[test]
fn review_modes() {
    let facts = settlement::generate_settlement();
    let root = Path::new("target/settlement");
    let input: Value = serde_json::from_slice(&fs::read(root.join("input.json")).unwrap()).unwrap();
    let tx = fs::read(root.join("tx.mol")).unwrap();
    let mut developer = input.clone();
    let mut architect = input.clone();
    let genesis = input["network"]["genesis_hash"].as_str().unwrap();
    let mut recipe = json!({"roots":["settle"],"actions":{"settle":{"children":["limit","order"]}}});
    for (i, id) in ["limit", "order"].into_iter().enumerate() {
        let path = root.join(id).canonicalize().unwrap();
        freeze(&path, genesis);
        let p = camino::Utf8Path::from_path(&path).unwrap();
        let entry = EntrySelection::Lock("unlock".to_owned());
        let module = compile_ordinary_module(p, "dev", Default::default(), entry.clone()).unwrap();
        let verified = compile_module(p, "dev", Default::default(), entry).unwrap();
        let [elf, metadata, lowering, map] = verified.bundle();
        assert_eq!(elf, module.artifact());
        assert_eq!(elf, fs::read(root.join(format!("{id}.elf"))).unwrap());
        fs::write(root.join(format!("{id}.compiled.json")), serde_json::to_vec(module.metadata()).unwrap()).unwrap();
        fs::write(root.join(format!("{id}.checked.json")), metadata).unwrap();
        fs::write(root.join(format!("{id}.lowering.json")), lowering).unwrap();
        fs::write(root.join(format!("{id}.map.json")), map).unwrap();
        for v in [&mut developer, &mut architect] {
            v["artifacts"][i]["package_coordinate"] = json!(module.package_coordinate());
            v["artifacts"][i]["lock_node_id"] = json!(module.lock_node_identity());
        }
        developer["artifacts"][i]["compiled_source"] = json!({"package":id,"environment":"dev"});
        developer["artifacts"][i]["files"] = json!({"artifact":format!("{id}.elf"),"metadata":format!("{id}.compiled.json")});
        architect["artifacts"][i]["files"] = json!({"artifact":format!("{id}.elf"),"metadata":format!("{id}.checked.json"),
            "lowering_record":format!("{id}.lowering.json"),"source_map":format!("{id}.map.json")});
        recipe["actions"][id] = json!({"inputs":["spend"],"outputs":["receive"],
            "entry":{"location":"input","port":"spend","entry":input["artifacts"][i]["entry"],"script_role":"lock",
            "script":input["artifacts"][i]["deployment"]["script"]}});
    }
    let parse = |value: Value| serde_json::from_value::<Recipe>(value).unwrap();
    let plan = parse(recipe.clone()).plan().unwrap();
    let cells = |key: &str, port: &str| {
        ["limit", "order"]
            .into_iter()
            .enumerate()
            .map(|(i, id)| (RecipeRole::new(id, port), input["transaction"][key][i].clone()))
            .collect()
    };
    for v in [&mut developer, &mut architect] {
        v["transaction"]["inputs"] = json!(plan.bind_inputs(cells("inputs", "spend")).unwrap());
        v["transaction"]["outputs"] = json!(plan.bind_outputs(cells("outputs", "receive")).unwrap());
    }
    let write = |name: &str, data: &Value| fs::write(root.join(name), serde_json::to_vec_pretty(data).unwrap()).unwrap();
    write("developer.json", &developer);
    write("architect.json", &architect);
    write("recipe.json", &recipe);
    assert_eq!(recipe, serde_json::from_str::<Value>(include_str!("../recipe.json")).unwrap());
    let compiled = check_compiled_protocol_bundle_file(&root.join("developer.json")).unwrap();
    let checked = check_protocol_bundle_file(&root.join("architect.json")).unwrap();
    assert_eq!(compiled.status, "ok");
    assert_eq!(checked.status, "ok");
    plan.check_compiled_projection(&compiled.bundle).unwrap();
    plan.check_bundle(&checked.bundle).unwrap();
    let mut reversed = recipe.clone();
    reversed["actions"]["settle"]["children"] = json!(["order", "limit"]);
    let swapped = parse(reversed).plan().unwrap();
    assert!(swapped.check_compiled_projection(&compiled.bundle).is_err());
    assert!(swapped.check_bundle(&checked.bundle).is_err());
    recipe["actions"]["settle"]["children"] = json!(["limit", "limit"]);
    assert!(parse(recipe).plan().is_err());
    let ordinary = serde_json::to_vec(&compiled).unwrap();
    let independent = serde_json::to_vec(&checked).unwrap();
    assert!(materialize_protocol_bundle_report(&ordinary).is_err());
    assert!(materialize_compiled_protocol_bundle_report(&ordinary, &checked.bundle_hash).is_err());
    let (a, dev) = materialize_compiled_protocol_bundle_report(&ordinary, &compiled.bundle_hash).unwrap();
    let (b, arch) = materialize_protocol_bundle_report(&independent).unwrap();
    use ckb_testtool::ckb_types::prelude::Entity;
    assert_eq!(a.data().as_slice(), tx);
    assert_eq!(b.data().as_slice(), tx);
    let evidence = json!({"developer":dev.artifact_assurance,"architect":arch.artifact_assurance,"execution_order":plan.execution_order(),
        "raw_transaction_hash":dev.raw_transaction_hash,"tx_bytes":tx.len(),"cycles":facts["whole_tx_cycles"],"groups":facts["vm_cases"][0]["groups"]});
    write("modes.json", &evidence);
    assert_eq!(evidence, serde_json::from_str::<Value>(include_str!("../modes.json")).unwrap());
    eprintln!("{evidence}");
}
