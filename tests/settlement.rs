//! Two independently compiled Locks settle through the original xUDT Type.
#[allow(dead_code)]
#[path = "../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
#[path = "../.deps/cellscript/tests/support/cost_trace.rs"]
mod cost_trace;
use cellscript::protocol_bundle::{ProtocolBundleInput, check_protocol_bundle};
use cellscript_ckb_adapter::materialize_protocol_bundle_report;
use ckb_testtool::ckb_script::ScriptGroupType;
use ckb_testtool::{
    ckb_types::{bytes::Bytes, core::ScriptHashType, packed, prelude::*},
    context::Context,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

fn hex0(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(bytes))
}
fn hash(bytes: &[u8]) -> String {
    hex0(&cellscript::ckb_blake2b256(bytes))
}
fn identity(script: &packed::Script) -> Value {
    assert_eq!(u8::from(script.hash_type()), 4);
    json!({"code_hash":hex0(script.code_hash().as_slice()),"hash_type":"data2","args":hex0(&script.args().raw_data())})
}
fn point(op: &packed::OutPoint) -> Value {
    json!({"tx_hash":hex0(op.tx_hash().as_slice()),"index":u32::from(op.index())})
}
fn dep(op: &packed::OutPoint) -> Value {
    json!({"out_point":point(op),"dep_type":"code"})
}

fn build(root: &Path, id: &str, source: &str) -> (Bytes, String) {
    let folder = root.join(id);
    fs::create_dir_all(folder.join("src")).unwrap();
    for name in ["Cell.toml", "Cell.lock"] {
        fs::copy(format!("composition/{id}/{name}"), folder.join(name)).unwrap();
    }
    fs::copy(source, folder.join("src/main.cell")).unwrap();
    let pin = fs::read(folder.join("Cell.lock")).unwrap();
    let result = cellscript::compile_path_with_executable_surface_policy(
        folder.to_str().unwrap(),
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        Some(cellscript::CompileEntryScope::Lock("unlock".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    result.validate().unwrap();
    assert_eq!(cellscript::proof_plan::soundness::check_metadata(&result.metadata, true).issue_count, 0);
    assert_eq!(fs::read(folder.join("Cell.lock")).unwrap(), pin);
    let file = camino::Utf8PathBuf::from_path_buf(root.join(format!("{id}.elf"))).unwrap();
    result.write_to_path(&file).unwrap();
    result.write_metadata_to_path(&result.default_metadata_path(&file)).unwrap();
    result.write_verified_artifact_sidecars(&file).unwrap().unwrap();
    let bytes = fs::read(file).unwrap();
    assert_eq!(cellscript::ckb_blake2b256(&bytes), result.artifact_hash);
    (bytes.into(), format!("sha256:{}", hex::encode(Sha256::digest(pin))))
}

const CAP: u64 = 100_000_000_000;
const FILL: u64 = 10_000_000_000;
fn amount_data(n: u128) -> Bytes {
    let mut data = n.to_le_bytes().to_vec();
    data.extend(1u32.to_le_bytes());
    data.extend([0x55; 32]);
    data.extend(5u32.to_le_bytes());
    for mul in [0u64, 0, 1, 1] {
        data.extend(mul.to_le_bytes());
    }
    data.push(6);
    data.into()
}

#[test]
fn settlement_bundle() {
    let evidence = generate_settlement();
    let recorded = fs::read_to_string("docs/settlement.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&recorded).unwrap(), evidence);
}

pub(crate) fn generate_settlement() -> Value {
    let root = Path::new("target/settlement");
    let mut ctx = Context::new_with_deterministic_rng();
    let (limit, limit_pin) = build(root, "limit", "src/match_order.cell");
    let (order, order_pin) = build(root, "order", ".deps/nervina/src/order.cell");
    let external = include_bytes!("benchmarks/ickb_diff/original_binaries/xudt");
    assert_eq!(hex::encode(Sha256::digest(external)), "e9b92e5783f692f6ee99ca20eeda5f3da282e0f4010eb4fbd3db4e3058239349");
    let code = [ctx.deploy_cell(limit), ctx.deploy_cell(order), ctx.deploy_cell(Bytes::copy_from_slice(external))];
    let mut script = |i: usize, args: Vec<u8>| ctx.build_script_with_hash_type(&code[i], ScriptHashType::Data2, args.into()).unwrap();
    let token = script(2, vec![0x7b; 32]);
    let owner = packed::Script::new_builder()
        .code_hash([0x88u8; 32].pack())
        .hash_type(ScriptHashType::Data2)
        .args(Bytes::from(vec![0x89; 20]).pack())
        .build();
    let mut args = owner.as_slice().to_vec();
    args.push(2);
    args.extend((FILL as u128).to_be_bytes());
    args.extend(token.calc_script_hash().as_slice());
    let locks = [script(0, vec![]), script(1, args)];
    let network = json!({"chain_id":"ckb-local-fixture","genesis_hash":hash(b"synthetic local order settlement")});
    let artifacts: Vec<Value> = ["limit", "order"]
        .into_iter()
        .zip([limit_pin, order_pin])
        .enumerate()
        .map(|(i, (id, pin))| {
            json!({
                "id":id,"package_coordinate":format!("settlement-{id}@0.1.0"),"lock_node_id":pin,
                "script_role":"lock","entry":{"kind":"lock","name":"unlock"},
                "files":{"artifact":format!("{id}.elf"),"metadata":format!("{id}.elf.meta.json"),
                "lowering_record":format!("{id}.elf.lowering.json"),"source_map":format!("{id}.elf.sourcemap.json")},
                "deployment":{"network":network,"artifact_hash":hex::encode(locks[i].code_hash().as_slice()),
                "script":identity(&locks[i]),"code_cell_dep":dep(&code[i])}
            })
        })
        .collect();
    let slot = |lock: &packed::Script, capacity: u64, data: &[u8], typed: bool| {
        json!({
            "lock":identity(lock),"type":typed.then(||identity(&token)),"capacity":capacity,
            "data":hex0(data),"cell_commitment":hash(data)
        })
    };
    let mut inputs = vec![];
    for (i, lock) in locks.iter().enumerate() {
        let op = packed::OutPoint::new_builder().tx_hash([0xa3u8; 32].pack()).index(i as u32).build();
        let data = if i == 0 { amount_data(2 * FILL as u128) } else { Bytes::new() };
        let cell =
            packed::CellOutput::new_builder().capacity(CAP).lock(lock.clone()).type_((i == 0).then(|| token.clone()).pack()).build();
        ctx.create_cell_with_out_point(op.clone(), cell, data.clone());
        let mut input = slot(lock, CAP, &data, i == 0);
        input["out_point"] = point(&op);
        input["since"] = json!(0);
        inputs.push(input);
    }
    let outputs =
        [slot(&locks[0], CAP + FILL, &amount_data(FILL as u128), true), slot(&owner, CAP - FILL, &(FILL as u128).to_le_bytes(), true)];
    let mut roles = vec![];
    for (location, slots) in [("input", inputs.as_slice()), ("output", outputs.as_slice())] {
        for (i, cell) in slots.iter().enumerate() {
            roles.push(json!({"artifact":artifacts[i]["id"],"name":format!("{location}-{i}"),
                "location":location,"index":i,"ownership":"exclusive","expected_lock":cell["lock"],
                "expected_type":cell["type"],"cell_commitment":cell["cell_commitment"],"exact_capacity":cell["capacity"]}));
        }
    }
    let input: ProtocolBundleInput = serde_json::from_value(json!({
        "schema":"cellscript-protocol-bundle-input-v1","network":network,"artifacts":artifacts,"roles":roles,
        "transaction":{"version":0,"inputs":inputs,"outputs":outputs,"witnesses":[{},{}],
        "cell_deps":code.iter().map(dep).collect::<Vec<_>>(),"header_deps":[],
        "fee_policy_hash":hash(b"zero fee"),"change_policy_hash":hash(b"two outputs only")}
    }))
    .unwrap();
    fs::write(root.join("input.json"), serde_json::to_string_pretty(&input).unwrap()).unwrap();
    let report = check_protocol_bundle(&input, root).unwrap();
    assert_eq!(report.status, "ok", "{:?}", report.conflicts);
    let bytes = serde_json::to_vec_pretty(&report).unwrap();
    fs::write(root.join("report.json"), &bytes).unwrap();
    let (tx, materialized) = materialize_protocol_bundle_report(&bytes).unwrap();
    let metadata = serde_json::to_value(&report.evidence).unwrap();
    assert_eq!(metadata["structural_verification"], "verified");
    for id in ["limit", "order"] {
        assert_eq!(metadata["metadata_transaction_validation"][id]["status"], "ok");
    }
    assert_eq!(metadata["ckb_vm_execution"], "not-executed");
    assert_eq!(materialized.fee_shannons, 0);
    assert_eq!(materialized.input_capacity_shannons, 2 * CAP);
    assert_eq!(materialized.output_capacity_shannons, 2 * CAP);
    assert_eq!(materialized.raw_transaction_hash, hex0(tx.hash().as_slice()));
    fs::write(root.join("tx.mol"), tx.data().as_slice()).unwrap();
    let (cycles, results) = measure(
        &ctx,
        &tx,
        &locks,
        &token,
        &[&fs::read(root.join("limit.elf")).unwrap(), &fs::read(root.join("order.elf")).unwrap(), external],
    );
    let mut invalid = input.clone();
    let mut duplicate = invalid.roles[0].clone();
    duplicate.artifact = "order".to_owned();
    duplicate.name = "duplicate".to_owned();
    invalid.roles.push(duplicate);
    invalid.roles[2].exact_capacity = Some(CAP + FILL - 1);
    let rejected = check_protocol_bundle(&invalid, root).unwrap();
    let errors: Vec<_> = rejected.conflicts.iter().map(|c| c.code.as_str()).collect();
    for code in ["PB200", "PB206"] {
        assert!(errors.contains(&code), "{errors:?}");
    }
    assert!(materialize_protocol_bundle_report(&serde_json::to_vec(&rejected).unwrap()).is_err());
    let mut changed = serde_json::to_value(&report).unwrap();
    changed["bundle"]["transaction"]["outputs"][1]["capacity"] = json!(CAP - FILL + 1);
    assert!(materialize_protocol_bundle_report(&serde_json::to_vec(&changed).unwrap()).is_err());
    let summary = json!({"bundle_hash":report.bundle_hash,"materialized":materialized,
        "whole_tx_cycles":cycles,"conflicts":errors,"vm_cases":results});
    fs::write(root.join("evidence.json"), serde_json::to_string_pretty(&summary).unwrap() + "\n").unwrap();
    // Re-admit the written manifest and check the complete host-bound report.
    let replay = cellscript::protocol_bundle::check_protocol_bundle_file(&root.join("input.json")).unwrap();
    assert_eq!(serde_json::to_vec_pretty(&replay).unwrap(), bytes);
    assert_eq!(materialized.bundle_hash, report.bundle_hash);
    let mut stable = serde_json::to_value(&report.bundle).unwrap();
    let mut identities = vec![];
    for artifact in stable["artifacts"].as_array_mut().unwrap() {
        let id = artifact["id"].as_str().unwrap().to_owned();
        let metadata: cellscript::CompileMetadata =
            serde_json::from_slice(&fs::read(root.join(format!("{id}.elf.meta.json"))).unwrap()).unwrap();
        assert_eq!(metadata.source_units.len(), 1);
        let path = root.join(&id).join("src/main.cell").canonicalize().unwrap();
        assert_eq!(Path::new(&metadata.source_units[0].path), path);
        assert_eq!(metadata.source_units[0].hash, hex::encode(cellscript::ckb_blake2b256(&fs::read(path).unwrap())));
        let native = cellscript_artifact_checker::canonical_hash("cellscript-compile-metadata", &metadata).unwrap();
        assert_eq!(artifact["metadata_hash"], native);
        // Only this diagnostic projection is portable. It is never used for admission.
        artifact.as_object_mut().unwrap().remove("metadata_hash").unwrap();
        identities.push(json!({"id":id,"source_content_hash":metadata.source_content_hash.unwrap(),
            "exact_handle_hash":artifact["exact_handle_hash"],"verified_bundle_id":artifact["verified_bundle_id"]}));
    }
    let mut portable = summary.clone();
    assert_eq!(portable.as_object_mut().unwrap().remove("bundle_hash").unwrap(), report.bundle_hash);
    assert_eq!(portable["materialized"].as_object_mut().unwrap().remove("bundle_hash").unwrap(), report.bundle_hash);
    portable["participants"] = json!(identities);
    portable["resolved_fields_sha256"] = json!(hex::encode(Sha256::digest(serde_json::to_vec(&stable).unwrap())));
    fs::write(root.join("portable.json"), serde_json::to_string_pretty(&portable).unwrap() + "\n").unwrap();
    portable
}

use ckb_testtool::ckb_types::core::TransactionView;

fn measure(
    ctx: &Context,
    tx: &TransactionView,
    locks: &[packed::Script; 2],
    token: &packed::Script,
    programs: &[&[u8]; 3],
) -> (u64, Vec<Value>) {
    let cycles = ctx.verify_tx(tx, 100_000_000).unwrap();
    let mut results = vec![];
    let mut baseline = 0;
    for (case, ckb, udt, paid, failure) in [
        ("settle", FILL, FILL, FILL, None),
        ("one-shannon-short", FILL - 1, FILL, FILL, Some(0)),
        ("one-token-unit-short", FILL, FILL + 1, FILL - 1, Some(1)),
        ("nonconserving", FILL, FILL, FILL + 1, Some(2)),
    ] {
        // Each control differs from its own settlement by one unit or one shannon.
        let altered = tx
            .as_advanced_builder()
            .set_outputs(vec![
                tx.outputs().get(0).unwrap().as_builder().capacity(CAP + ckb).build(),
                tx.outputs().get(1).unwrap().as_builder().capacity(CAP - ckb).build(),
            ])
            .set_outputs_data(vec![amount_data(udt as u128).pack(), Bytes::from((paid as u128).to_le_bytes().to_vec()).pack()])
            .build();
        if failure.is_none() {
            assert_eq!(altered.data().as_slice(), tx.data().as_slice());
        }
        assert_eq!(ctx.verify_tx(&altered, 100_000_000).is_ok(), failure.is_none(), "{case}");
        let mut groups = vec![];
        for (i, (script, kind)) in
            [(&locks[0], ScriptGroupType::Lock), (&locks[1], ScriptGroupType::Lock), (token, ScriptGroupType::Type)]
                .into_iter()
                .enumerate()
        {
            let trace = cost_trace::measure(ctx, &altered, script, kind, 100_000_000);
            assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
            assert_eq!(trace.exit_code == Some(0), Some(i) != failure, "{case} group {i}");
            let [vm] = trace.vms.as_slice() else { panic!("unexpected VM count") };
            let expected = programs[i];
            assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(expected)));
            if failure.is_none() {
                baseline += trace.authoritative_cycles.unwrap();
            }
            groups.push(json!({"program":(["limit","order","xudt"][i]),"cycles":trace.authoritative_cycles,
                "exit":trace.exit_code,"sha256":vm.program_sha256,"stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes}));
        }
        results.push(json!({"case":case,"groups":groups,"tx_hash":hex0(altered.hash().as_slice())}));
    }
    assert_eq!(baseline, cycles);

    (cycles, results)
}

#[test]
#[ignore = "scripts/compare-settlement.sh builds the original Nervina ELF with a separate toolchain"]
fn compare_lock_replacements() {
    let root = Path::new("target/settlement");
    let raw = fs::read(root.join("tx.mol")).unwrap();
    let admitted = packed::Transaction::from_slice(&raw).unwrap().into_view();
    let recorded: Value = serde_json::from_str(include_str!("../docs/settlement.json")).unwrap();
    assert_eq!(recorded["materialized"]["raw_transaction_hash"], hex0(admitted.hash().as_slice()));
    let cs_limit = fs::read(root.join("limit.elf")).unwrap();
    let cs_order = fs::read(root.join("order.elf")).unwrap();
    let rust_limit = include_bytes!("benchmarks/ickb_diff/original_binaries/limit_order");
    let rust_order = fs::read(".deps/nervina/target/dex-lock").unwrap();
    let xudt = include_bytes!("benchmarks/ickb_diff/original_binaries/xudt");
    let native: Value = serde_json::from_str(&fs::read_to_string(".deps/nervina/docs/orders.json").unwrap()).unwrap();
    assert_eq!(hex::encode(Sha256::digest(&rust_order)), native[0]["upstream"]["elf_sha256"]);
    assert_eq!(hex::encode(Sha256::digest(rust_limit)), "baf689bea596f8206d8c80e914ef36f828c9f95dad72049d2595c824df90da3a");
    let token = admitted.outputs().get(0).unwrap().type_().to_opt().unwrap();
    let owner = admitted.outputs().get(1).unwrap().lock();
    let mut args = owner.as_slice().to_vec();
    args.push(2);
    args.extend((FILL as u128).to_be_bytes());
    args.extend(token.calc_script_hash().as_slice());
    let mut rows = vec![];
    for (limit, order) in [(false, false), (true, false), (false, true), (true, true)] {
        let programs: [&[u8]; 3] = [if limit { &cs_limit } else { rust_limit }, if order { &cs_order } else { &rust_order }, xudt];
        let mut ctx = Context::new_with_deterministic_rng();
        let deps = programs.map(|p| ctx.deploy_cell(Bytes::copy_from_slice(p)));
        let locks = [
            ctx.build_script_with_hash_type(&deps[0], ScriptHashType::Data2, Bytes::new()).unwrap(),
            ctx.build_script_with_hash_type(&deps[1], ScriptHashType::Data2, Bytes::copy_from_slice(&args)).unwrap(),
        ];
        for (i, lock) in locks.iter().enumerate() {
            let prev = admitted.inputs().get(i).unwrap().previous_output();
            let data = if i == 0 { amount_data(2 * FILL as u128) } else { Bytes::new() };
            let output = packed::CellOutput::new_builder()
                .capacity(CAP)
                .lock(lock.clone())
                .type_((i == 0).then(|| token.clone()).pack())
                .build();
            ctx.create_cell_with_out_point(prev, output, data);
        }
        let tx = admitted
            .as_advanced_builder()
            .set_cell_deps(deps.into_iter().map(|p| packed::CellDep::new_builder().out_point(p).build()).collect())
            .set_outputs(vec![
                admitted.outputs().get(0).unwrap().as_builder().lock(locks[0].clone()).build(),
                admitted.outputs().get(1).unwrap(),
            ])
            .build();
        assert_eq!(tx.data().as_slice().len(), raw.len());
        if limit && order {
            assert_eq!(tx.data().as_slice(), raw);
        }
        let (cycles, cases) = measure(&ctx, &tx, &locks, &token, &programs);
        if limit && order {
            assert_eq!(recorded["vm_cases"], json!(cases));
        }
        rows.push(json!({"limit_cellscript":limit,"order_cellscript":order,"cycles":cycles,"cases":cases}));
    }
    fs::write(root.join("replacements.json"), serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let expected = fs::read_to_string("docs/replacements.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&expected).unwrap(), json!(rows));
}
