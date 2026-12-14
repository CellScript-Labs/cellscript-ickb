// SPDX-License-Identifier: MIT
//! Reproduce Logic Type admission with the frozen secp256k1 authorization.
use cellscript::{
    package::frozen_interface::{EntrySelection, compile_module, compile_ordinary_module},
    protocol_bundle::{
        check_compiled_protocol_bundle_file, check_protocol_bundle_file,
        recipe::{Recipe, RecipeRole},
    },
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn hash(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(cellscript::ckb_blake2b256(bytes)))
}
fn decode(x: &Value) -> Vec<u8> {
    hex::decode(x.as_str().unwrap().strip_prefix("0x").unwrap()).unwrap()
}
fn number(x: &Value) -> u64 {
    u64::from_str_radix(x.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}
fn point(x: &Value) -> Value {
    json!({"index":number(&x["index"]),"tx_hash":x["tx_hash"]})
}
fn write(path: &Path, data: &Value) {
    fs::write(path, serde_json::to_string_pretty(data).unwrap() + "\n").unwrap()
}

// Bind the package and genesis from the archived lock, independently of transaction data.
fn stage(path: &Path, dual: bool) {
    fs::create_dir_all(path.join("src")).unwrap();
    fs::copy("src/logic.cell", path.join("src/main.cell")).unwrap();
    for file in ["Cell.toml", "Cell.lock"] {
        fs::copy(Path::new("research/logic-admission").join(if dual { "dual" } else { "package" }).join(file), path.join(file)).unwrap();
    }
}

fn cell(tx: &Value, i: usize) -> Value {
    let out = &tx["outputs"][i];
    let data = &tx["outputs_data"][i];
    let packed: packed::CellOutput = serde_json::from_value::<ckb_jsonrpc_types::CellOutput>(out.clone()).unwrap().into();
    let commitment = hash(&[packed.as_slice(), &decode(data)].concat());
    json!({"cell_commitment":commitment,"capacity":number(&out["capacity"]),"lock":out["lock"],"type":out["type"],"data":data})
}
fn bytes(v: &[u8]) -> String {
    format!("0x{}", hex::encode(v))
}
fn sha(v: &[u8]) -> String {
    bytes(&Sha256::digest(v))
}
fn unpack(tx: &Value) -> packed::Transaction {
    serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone()).unwrap().into()
}
fn script_hash(script: &Value) -> String {
    let script: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(script.clone()).unwrap().into();
    bytes(script.calc_script_hash().as_slice())
}

fn main() {
    let arg = std::env::args().nth(1).unwrap();
    let dual = arg == "dual-data2";
    let profile = match arg.as_str() {
        "logic" | "withdrawal" => "data1",
        "withdrawal-data2" | "dual-data2" => "data2",
        other => panic!("unexpected profile {other}"),
    };
    let path = format!("docs/signed-{arg}.json");
    let input = fs::read(path).unwrap();
    let data: Value = serde_json::from_slice(&input).unwrap();
    let network = &data["network"];
    let saved = &data["cellscript"];
    assert_eq!(network["chain_id"], "ckb_integration_test");
    let dir = format!("target/logic-review-{arg}");
    let work = Path::new(&dir);
    let pkg = work.join("receipt");
    stage(&pkg, dual);
    let path = pkg.canonicalize().unwrap();
    let root = camino::Utf8Path::from_path(&path).unwrap();
    let entry = if dual { EntrySelection::Artifact("logic".into()) } else { EntrySelection::Action("verify".into()) };
    let module = compile_ordinary_module(root, "dev", Default::default(), entry.clone()).unwrap();
    let independent = compile_module(root, "dev", Default::default(), entry).unwrap();
    let [elf, metadata, record, map] = independent.bundle();
    let digest = format!("0x{}", hex::encode(Sha256::digest(elf)));
    eprintln!("Logic {} bytes {digest}", elf.len());
    assert_eq!(module.artifact(), elf);
    let (chain, genesis) = module.deployment_network();
    assert_eq!(*network, json!({"chain_id":chain,"genesis_hash":genesis}));
    let strict = cellscript::proof_plan::soundness::check_metadata(module.metadata(), true);
    assert_eq!(strict.issue_count, 0, "{:?}", strict.issues);
    let public = fs::read(if dual { "target/dual-package/build/main.elf" } else { "target/artifacts/logic.elf" }).unwrap();
    if dual {
        let contract = &module.metadata().typed_semantics.foundation.entry_contract;
        assert_eq!(contract.script_role, "lock-and-type");
        assert_eq!(contract.trigger, "lock-or-type-group");
        assert_eq!(contract.exact_entry, "action:verify");
        let control = work.join("plain");
        stage(&control, false);
        fs::copy("research/logic-admission/dual/plain.lock", control.join("Cell.lock")).unwrap();
        let plain = compile_ordinary_module(camino::Utf8Path::from_path(&control.canonicalize().unwrap()).unwrap(),
            "dev", Default::default(), EntrySelection::Action("verify".into())).unwrap();
        assert_eq!(plain.artifact(), elf, "shared role changed machine bytes");
        assert_eq!(plain.metadata().typed_semantics.foundation.entry_contract.script_role, "type");
        assert_ne!(plain.metadata().typed_semantics_hash, module.metadata().typed_semantics_hash);
    }
    assert_eq!(digest, sha(&public), "deployment differs");
    assert_eq!(elf, public);
    let xudt = fs::read("tests/benchmarks/ickb_diff/original_binaries/xudt").unwrap();
    let logic = json!({"code_hash":hash(elf),"args":"0x","hash_type":profile});
    let token = json!({"code_hash":hash(&xudt),"args":format!("{}00000080",script_hash(&logic)),"hash_type":"data1"});
    assert_eq!(saved["code_sha256"], json!([digest, sha(&xudt)]));
    // Restore both omitted binaries before trusting the referenced code and funding outputs.
    let mut restored = saved["deployment"]["tx"].clone();
    for (i, bin) in [elf, xudt.as_slice()].into_iter().enumerate() {
        assert!(restored["outputs_data"][i].is_null());
        restored["outputs_data"][i] = json!(bytes(bin));
    }
    assert_eq!(saved["deployment"]["tx_hash"], bytes(unpack(&restored).calc_tx_hash().as_slice()));
    assert_eq!(saved["deployment"]["status"]["status"], "committed");
    let ty = &saved["deposit"]["tx"]["outputs"][1]["type"];
    assert_eq!(*ty, logic);
    assert_eq!(saved["deposit"]["tx"]["outputs"][0]["lock"], logic);
    assert_eq!(saved["mint"]["tx"]["outputs"][0]["type"], token);
    assert_eq!(saved["transfer"]["tx"]["outputs"][0]["type"], token);
    let index = 0;
    let action = &module.metadata().actions[0];
    assert!(action.params.is_empty());
    assert_eq!(action.name, "verify");
    fs::write(work.join("receipt.elf"), elf).unwrap();
    fs::write(work.join("metadata.json"), metadata).unwrap();
    fs::write(work.join("record.json"), record).unwrap();
    fs::write(work.join("map.json"), map).unwrap();
    write(&work.join("ordinary.json"), &serde_json::to_value(module.metadata()).unwrap());
    let mut descriptors = vec![];
    for (name, file) in [("developer", "ordinary.json"), ("architect", "metadata.json")] {
        let status = Command::new(std::env::var("SDK_CLI").unwrap())
            .current_dir(work)
            .args(["gen-builder", "--metadata", file, "--target", "typescript", "--output", &format!("{name}-sdk")])
            .status()
            .unwrap();
        assert!(status.success());
        let mut item = json!({"id":"receipt","package_coordinate":module.package_coordinate(),"lock_node_id":module.lock_node_identity(),
            "entry":{"kind":"action","name":"verify"},"script_role":"type",
            "files":{"artifact":"receipt.elf","metadata":file,"builder_manifest":format!("{name}-sdk/cellscript-builder-manifest.json")},
            "deployment":{"network":network,"artifact_hash":hex::encode(cellscript::ckb_blake2b256(elf)),"script":ty,
            "code_cell_dep":{"out_point":{"tx_hash":saved["deployment"]["tx_hash"],"index":index},"dep_type":"code"}}});
        if name == "developer" {
            item["compiled_source"] = json!({"package":"receipt","environment":"dev"});
            if dual {
                item["compiled_source"]["artifact"] = json!("logic");
            }
        } else {
            item["files"]["lowering_record"] = json!("record.json");
            item["files"]["source_map"] = json!("map.json");
        }
        descriptors.push(item);
    }
    let profile_info = &module.metadata().target_profile;
    assert_eq!(profile_info.minimum_vm_version, 2);
    assert_eq!(profile_info.deployment_hash_types, ["data2"]);
    assert_eq!(!saved["withdrawal"].is_null(), arg != "logic");
    let mut steps = vec![];
    for name in ["deposit", "mint", "transfer", "withdrawal"] {
        if !saved[name].is_null() {
            steps.push(review(work, saved, network, &descriptors, name, dual));
        }
    }
    let revision = if dual { include_str!("../dual/compiler.rev") } else { include_str!("../compiler.rev") };
    let result = json!({"compiler":revision.trim(),
        "public_compiler":fs::read_to_string("compiler.rev").unwrap().trim(),
        "sdk":include_str!("../sdk.rev").trim(),"network":network,
        "receipt_sha256":sha(&input),"logic_source_sha256":sha(&fs::read("src/logic.cell").unwrap()),
        "deployment":saved["deployment"]["tx_hash"],"logic_elf_bytes":elf.len(),"logic_elf_sha256":digest,
        "logic_script_hash":script_hash(&logic),"token_script_hash":script_hash(&token),
        "proof_records":module.metadata().runtime.proof_plan.len(),"strict_issues":strict.issue_count,
        "effects":action.effects,"profile":profile_info,"logic_hash_type":profile,"steps":steps});
    write(&work.join("evidence.json"), &result);
}

fn review(work: &Path, saved: &Value, network: &Value, items: &[Value], name: &str, dual: bool) -> Value {
    let receipt = &saved[name];
    assert_eq!(receipt["status"]["status"], "committed");
    let tx = &receipt["tx"];
    let original = unpack(tx);
    assert_eq!(receipt["tx_hash"], bytes(original.calc_tx_hash().as_slice()));
    let logic = &items[0]["deployment"]["script"];
    let (parents, ins, outs) = match name {
        "deposit" => (vec![("deployment", 2)], vec!["funding"], vec!["deposit", "receipt"]),
        "mint" => (vec![("deposit", 1)], vec!["receipt"], vec!["minted"]),
        "transfer" => (vec![("mint", 0)], vec!["minted"], vec!["recipient"]),
        "withdrawal" => (vec![("deposit", 0), ("transfer", 0)], vec!["principal", "tokens"], vec!["request", "change"]),
        _ => unreachable!(),
    };
    let mut inputs = vec![];
    for (i, input) in tx["inputs"].as_array().unwrap().iter().enumerate() {
        let (src, index) = parents[i];
        let parent = &saved[src];
        let prev = point(&input["previous_output"]);
        assert_eq!(prev, json!({"tx_hash":parent["tx_hash"],"index":index}));
        let mut v = cell(&parent["tx"], index);
        v["out_point"] = prev;
        v["since"] = json!(number(&input["since"]));
        inputs.push(v);
    }
    let outputs: Vec<_> = (0..original.raw().outputs().len()).map(|i| cell(tx, i)).collect();
    // Output Locks are dormant. Type groups can appear on either side.
    let input_locks: Vec<_> = inputs.iter().enumerate().filter(|(_, v)| v["lock"] == *logic).map(|(i, _)| i).collect();
    let type_matches =
        |cells: &[Value]| cells.iter().enumerate().filter(|(_, v)| v["type"] == *logic).map(|(i, _)| i).collect::<Vec<_>>();
    let types_in = type_matches(&inputs);
    let types_out = type_matches(&outputs);
    let mut recipe = json!({"roots":[name],"actions":{(name):{"inputs":ins,"outputs":outs}}});
    let mut roles = vec![];
    if name == "transfer" {
        assert!(input_locks.is_empty() && types_in.is_empty() && types_out.is_empty());
    } else {
        let (location, index, role, port) = match name {
            "deposit" => ("output", 1, "type", "receipt"),
            "mint" => ("input", 0, "type", "receipt"),
            "withdrawal" => ("input", 0, "lock", "principal"),
            _ => unreachable!(),
        };
        let group = match (role, location) {
            ("lock", _) => &input_locks,
            (_, "input") => &types_in,
            _ => &types_out,
        };
        assert_eq!(group.as_slice(), &[index]);
        assert_eq!(input_locks.len() + types_in.len() + types_out.len(), 1);
        recipe["actions"][name]["entry"] = json!({"entry":items[0]["entry"],"location":location,"port":port,
            "script_role":role,"script":logic});
        for (loc, ports, cells) in [("input", &ins, &inputs), ("output", &outs, &outputs)] {
            for (i, (port, v)) in ports.iter().zip(cells).enumerate() {
                roles.push(json!({"artifact":"receipt","name":port,"location":loc,"index":i,"ownership":"shared-read",
                    "expected_lock":v["lock"],"expected_type":v["type"],"cell_commitment":v["cell_commitment"],"exact_capacity":v["capacity"]}));
            }
        }
    }
    let parse = |recipe: Value| serde_json::from_value::<Recipe>(recipe).unwrap().plan().unwrap();
    let plan = parse(recipe.clone());
    let bind = |ports: &[&str], cells: Vec<Value>| {
        assert_eq!(ports.len(), cells.len());
        ports.iter().zip(cells).map(|(port, cell)| (RecipeRole::new(name, *port), cell)).collect()
    };
    let inputs = plan.bind_inputs(bind(&ins, inputs)).unwrap();
    let outputs = plan.bind_outputs(bind(&outs, outputs)).unwrap();
    let deps: Vec<_> = tx["cell_deps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!({"out_point":point(&d["out_point"]),"dep_type":d["dep_type"]}))
        .collect();
    let mut dep_claims = vec![];
    let mut header_claims = vec![];
    if name != "transfer" {
        for (i, d) in deps.iter().enumerate() {
            dep_claims.push(json!({"artifact":"receipt","name":format!("dependency-{i}"),"index":i,"cell_dep":d}));
        }
        assert!(deps.contains(&items[0]["deployment"]["code_cell_dep"]));
    }
    if matches!(name, "mint" | "withdrawal") {
        let header = &saved["deposit"]["header"]["hash"];
        assert_eq!(*header, saved["deposit"]["status"]["block_hash"]);
        assert_eq!(tx["header_deps"][0], *header);
        header_claims.push(json!({"artifact":"receipt","name":"deposit-header","index":0,"header_hash":header}));
    } else {
        assert_eq!(tx["header_deps"], json!([]));
    }
    // Signature checks belong to the signed receipt replay. Preserve all existing fields.
    let mut slots = vec![];
    for w in original.witnesses().into_iter() {
        let raw = w.raw_data();
        if raw.is_empty() {
            assert_eq!(name, "withdrawal");
            slots.push(json!({"raw":{"schema_hash":hash(b"empty-logic-lock-v1"),"bytes":"0x","commitment":hash(&raw)}}));
            continue;
        }
        let parsed = packed::WitnessArgs::from_slice(&raw).unwrap();
        assert!(parsed.input_type().is_none() && parsed.output_type().is_none());
        let lock = parsed.lock().to_opt().unwrap().raw_data();
        assert_eq!(lock.len(), 65);
        slots.push(json!({"lock":hash(&lock),"lock_bytes":bytes(&lock)}));
    }
    let mut input = json!({"schema":"cellscript-protocol-bundle-input-v1","network":network,
        "transaction":{"version":number(&tx["version"]),"inputs":inputs,"outputs":outputs,"cell_deps":deps,
            "header_deps":tx["header_deps"],"witnesses":slots,"fee_policy_hash":hash(b"no-fee"),
            "change_policy_hash":hash(b"exact-outputs")},
        "roles":roles,"header_deps":header_claims,"cell_deps":dep_claims,"witnesses":[]});
    if name == "withdrawal" {
        assert_eq!(slots.len(), 2);
        assert_eq!(slots[0]["raw"]["bytes"], "0x");
        input["witnesses"] = json!([{"name":"empty-placeholder","artifact":"receipt","index":0,"field":"raw",
            "ownership":"exclusive-write","abi":slots[0]["raw"]["schema_hash"],"value_commitment":slots[0]["raw"]["commitment"],
            "signing_domain":"fixed-empty-logic-lock-slot"}]);
    }
    let mut result = json!({"step":name,"node_status":receipt["status"]["status"],"tx_hash":receipt["tx_hash"],
        "signed_sha256":sha(original.as_slice()),"bytes":original.as_slice().len(),"recipe":recipe,
        "logic":{"input_locks":input_locks,"input_types":types_in,"output_types":types_out},
        "witness_sizes":original.witnesses().into_iter().map(|s|s.raw_data().len()).collect::<Vec<_>>()});
    // Keep each refusal at the boundary that produced it.
    let mut reports = vec![];
    for (mode, item) in ["developer", "architect"].into_iter().zip(items) {
        input["artifacts"] = if name == "transfer" { json!([]) } else { json!([item]) };
        if name == "withdrawal" {
            input["artifacts"][0]["script_role"] = json!("lock");
        }
        let path = work.join(format!("{name}-{mode}.json"));
        write(&path, &input);
        let check =
            |p: &Path| if mode == "developer" { check_compiled_protocol_bundle_file(p) } else { check_protocol_bundle_file(p) };
        let admission = check(&path);
        let reason = match (name, mode) {
            ("transfer", _) => Some("ProtocolBundle must contain between 1 and"),
            ("withdrawal", "developer") if !dual => Some("requires a direct Lock or Type artifact"),
            ("withdrawal", _) if !dual => Some("Script role Lock is incompatible with Action entry"),
            (_, _) if logic["hash_type"] == "data1" => Some("deployment hash_type 'data1' is outside target profile 'ckb'"),
            _ => None,
        };
        if let Some(reason) = reason {
            let err = admission.unwrap_err();
            assert!(err.message.contains(reason), "{err:?}");
            result[mode] = json!({"admitted":false,"reason":err.message});
            continue;
        }
        let report = admission.unwrap();
        assert_eq!(report.status, "ok", "{:?}", report.conflicts);
        assert_eq!(report.evidence.metadata_transaction_validation["receipt"].status, "ok");
        // The physical input and output cells stay fixed during these controls.
        let probe = work.join("changed.json");
        let mut changed = input.clone();
        let signer = usize::from(name == "withdrawal");
        let mut signature = decode(&slots[signer]["lock_bytes"]);
        signature[0] ^= 1;
        changed["transaction"]["witnesses"][signer]["lock_bytes"] = json!(bytes(&signature));
        write(&probe, &changed);
        let error = check(&probe).unwrap_err();
        assert!(error.message.contains(&format!("witness[{signer}].lock_bytes does not match")), "{error:?}");
        let mut changed = input.clone();
        changed["transaction"]["cell_deps"].as_array_mut().unwrap().swap(0, 1);
        write(&probe, &changed);
        let conflicts = check(&probe).unwrap().conflicts;
        assert!(conflicts.iter().any(|c| c.code == "PB203"));
        if matches!(name, "mint" | "withdrawal") {
            let mut changed = input.clone();
            changed["transaction"]["header_deps"] = json!([]);
            write(&probe, &changed);
            let conflicts = check(&probe).unwrap().conflicts;
            assert!(conflicts.iter().any(|c| c.code == "PB211"));
        }
        reports.push(report);
    }
    if reports.is_empty() {
        return result;
    }
    let [developer, architect] = reports.as_slice() else { unreachable!() };
    plan.check_compiled_projection(&developer.bundle).unwrap();
    plan.check_bundle(&architect.bundle).unwrap();
    // Output 0 is a DAO deposit or an xUDT Cell. Neither is the receipt Type head.
    let mut wrong = recipe.clone();
    let entry = &mut wrong["actions"][name]["entry"];
    if name == "withdrawal" {
        entry["port"] = json!(ins[1]);
    } else {
        entry["location"] = json!("output");
        entry["port"] = json!(outs[0]);
    }
    let misplaced = parse(wrong);
    assert!(misplaced.check_compiled_projection(&developer.bundle).is_err());
    assert!(misplaced.check_bundle(&architect.bundle).is_err());
    let dev = serde_json::to_vec(&developer).unwrap();
    let arch = serde_json::to_vec(&architect).unwrap();
    assert_ne!(developer.bundle_hash, architect.bundle_hash);
    assert!(materialize_protocol_bundle_report(&dev).is_err());
    assert!(materialize_compiled_protocol_bundle_report(&dev, &architect.bundle_hash).is_err());
    let (a, da) = materialize_compiled_protocol_bundle_report(&dev, &developer.bundle_hash).unwrap();
    let (b, db) = materialize_protocol_bundle_report(&arch).unwrap();
    assert_eq!(da.script_groups, db.script_groups);
    assert_eq!(da.script_groups.len(), 1);
    assert_eq!(da.artifact_assurance, "compiled-source");
    assert_eq!(db.artifact_assurance, "independent");
    for (mode, tx, ev) in [("developer", a, da), ("architect", b, db)] {
        assert_eq!(tx.data().as_slice(), original.as_slice());
        assert_eq!(ev.raw_transaction_hash, receipt["tx_hash"]);
        assert_eq!(ev.network_chain_id, network["chain_id"]);
        assert_eq!(ev.network_genesis_hash, network["genesis_hash"]);
        assert_eq!(ev.fee_shannons, 0);
        assert_eq!(ev.script_groups[0].script_hash, script_hash(logic));
        let lock = name == "withdrawal";
        assert_eq!(ev.script_groups[0].script_role, if lock { "lock" } else { "type" });
        assert_eq!(ev.script_groups[0].input_indexes.iter().map(|v| v.global_index as usize).collect::<Vec<_>>(), if lock { &input_locks } else { &types_in }.as_slice());
        assert_eq!(ev.script_groups[0].output_indexes.iter().map(|v| v.global_index as usize).collect::<Vec<_>>(), types_out);
        result[mode] = json!({"admitted":true,"assurance":ev.artifact_assurance,
            "fee_shannons":ev.fee_shannons,"materialized_group":ev.script_groups[0]});
    }
    result["controls"] = json!({"stale_signature_commitment":true,"cell_dep_order":"PB203","missing_claimed_header":if matches!(name,"mint"|"withdrawal"){Some("PB211")}else{None},
        "wrong_recipe_location":true,"assurance_mixing":true});
    result
}
