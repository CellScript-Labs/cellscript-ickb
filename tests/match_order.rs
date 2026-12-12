#[allow(dead_code)]
#[path = "../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
#[path = "../.deps/cellscript/tests/support/cost_trace.rs"]
mod cost_trace;

use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    ckb_script::ScriptGroupType,
    ckb_types::{
        bytes::Bytes,
        core::{TransactionBuilder, TransactionView},
        packed,
        prelude::*,
    },
    context::Context,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn observe(
    context: &Context,
    tx: &TransactionView,
    script: &packed::Script,
    role: ScriptGroupType,
    elf: &[u8],
    expected: bool,
) -> Value {
    let max = 100_000_000;
    let verdict = context.verify_tx(tx, max);
    let observed = cost_trace::measure(context, tx, script, role, max);
    assert_eq!(observed.status, "measured", "{:?}", observed.unavailable_reason);
    assert_eq!(verdict.is_ok(), expected, "whole transaction: {verdict:?}");
    assert_eq!(observed.exit_code == Some(0), expected, "group: {:?}", observed.exit_code);
    let [vm] = observed.vms.as_slice() else { panic!("expected exactly one VM") };
    assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
    assert!(observed.authoritative_cycles.unwrap() > 0);
    let lock = packed::Script::new_builder().args(Bytes::from(vec![0; 20]).pack()).build();
    let code = packed::CellOutput::new_builder().lock(lock).build();
    let occupied = code.occupied_capacity(ckb_testtool::ckb_types::core::Capacity::bytes(elf.len()).unwrap()).unwrap();
    assert_eq!(occupied.as_u64(), (elf.len() as u64 + 61) * 100_000_000);
    json!({
        "code_cell_shannons": occupied.as_u64(),
        "elf_sha256": vm.program_sha256, "elf_bytes": elf.len(),
        "exit": observed.exit_code, "group_cycles": observed.authoritative_cycles,
        "stack_bytes": vm.observed_stack_bytes, "touched_bytes": vm.touched_guest_page_bytes,
        "tx_bytes": tx.data().as_slice().len(), "script_hash": hex::encode(script.calc_script_hash().as_slice()),
    })
}

#[derive(Clone, Copy, Debug, serde::Serialize)]
struct Trade {
    name: &'static str,
    before: u128,
    after: u128,
    // Unoccupied capacity in shannons.
    x: u64,
    y: u64,
    ratios: [u64; 4],
    log: u8,
    exit: i8,
}

fn order_data(alt: bool, amount: u128, t: Trade) -> Bytes {
    let mut data = amount.to_le_bytes().to_vec();
    data.extend(1u32.to_le_bytes());
    data.extend([0x56; 32]);
    data.extend(7u32.to_le_bytes());
    for mul in t.ratios {
        data.extend(mul.to_le_bytes());
    }
    data.push(t.log);
    if alt {
        match t.name {
            "master-index" => data[52] += 1,
            "master-hash" => data[20] ^= 1,
            "changed-info" => data[88] += 1,
            "bad-action" => data[16] = 2,
            "short-data" => {
                data.pop();
            }
            _ => {}
        }
    }
    data.into()
}

fn execute(elf: &[u8], t: Trade) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let args = if t.name == "nonempty-args" { Bytes::from_static(b"x") } else { Bytes::new() };
    let lock = ctx.build_script(&code, args).unwrap();
    let asset = ctx.build_script(&aux, Bytes::from(vec![0x61; 32])).unwrap();
    let second = ctx.build_script(&aux, Bytes::from(vec![0x62; 32])).unwrap();
    let cell = |out: bool, free: u64, len: usize| {
        let ty = match (out, t.name) {
            (true, "changed-asset") => Some(second.clone()),
            (true, "missing-type") => None,
            _ => Some(asset.clone()),
        };
        let base = packed::CellOutput::new_builder().lock(lock.clone()).type_(ty.pack()).build();
        let occupied = base.occupied_capacity(ckb_testtool::ckb_types::core::Capacity::bytes(len).unwrap()).unwrap().as_u64();
        base.as_builder().capacity(occupied + free).build()
    };
    let data = order_data(false, t.before, t);
    let input = ctx.create_cell(cell(false, t.x, data.len()), data);
    let next = order_data(true, t.after, t);
    let mut builder = TransactionBuilder::default();
    if t.name == "shifted" {
        let extra = packed::CellOutput::new_builder().lock(second.clone()).capacity(50_000_000_000u64).build();
        let prev = ctx.create_cell(extra.clone(), Bytes::new());
        builder = builder
            .input(packed::CellInput::new_builder().previous_output(prev).build())
            .output(extra)
            .output_data(Bytes::new().pack());
    }
    let tx = ctx.complete_tx(
        builder
            .input(packed::CellInput::new_builder().previous_output(input).build())
            .output(cell(true, t.y, next.len()))
            .output_data(next.pack())
            .build(),
    );
    let obs = observe(&ctx, &tx, &lock, ScriptGroupType::Lock, elf, t.exit == 0);
    json!({"group":obs, "in":hex::encode(order_data(false,t.before,t)),"out":hex::encode(next)})
}

#[test]
fn matched_order_lock() {
    let build = cellscript::compile_path_with_executable_surface_policy(
        "src/match_order.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        Some(cellscript::CompileEntryScope::Lock("unlock".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    build.validate().unwrap();
    let metadata = serde_json::to_value(&build.metadata).unwrap();
    let lock = &metadata["locks"][0];
    let effects: Value = serde_json::from_str(include_str!("../docs/match-effects.json")).unwrap();
    assert_eq!(lock["effects"], effects);
    let claims = lock["proof_plan"].as_array().unwrap();
    assert_eq!(claims.len(), 21);
    assert!(claims.iter().all(|record| record["status"] == "ckb-runtime"));
    let strict = cellscript::proof_plan::soundness::check_metadata(&build.metadata, true);
    assert_eq!(strict.issue_count, 0);
    let candidate = cellscript::strip_vm_abi_trailer(&build.artifact_bytes);
    let reference = include_bytes!("benchmarks/ickb_diff/original_binaries/limit_order");
    assert_eq!(hex::encode(Sha256::digest(reference)), "baf689bea596f8206d8c80e914ef36f828c9f95dad72049d2595c824df90da3a");
    let base = Trade { name: "ckb-to-udt", before: 100, after: 164, x: 128, y: 64, ratios: [1, 1, 1, 1], log: 6, exit: 0 };
    let rev = Trade { name: "udt-to-ckb", before: 164, after: 100, x: 64, y: 128, ..base };
    let big = Trade { name: "wide", before: u128::MAX, after: u128::MAX - 64, ratios: [0, 0, u64::MAX, u64::MAX], ..rev };
    let mut cases = vec![
        base,
        rev,
        big,
        Trade { name: "wide-short", after: u128::MAX - 63, exit: 20, ..big },
        Trade { name: "wide-loss", after: u128::MAX - 65, exit: 18, ..big },
        Trade { name: "partial-short", x: 127, exit: 20, ..base },
        Trade { name: "fill-to-occupied", x: 1, y: 0, after: 101, ..base },
        Trade { name: "fill-to-zero", before: 1, after: 0, x: 0, y: 1, ..rev },
        Trade { name: "udt-full-minimum", before: 1, after: 0, x: 0, y: 1, log: 64, ..rev },
        Trade { name: "maximum-log", log: 64, exit: 20, ..rev },
        Trade { name: "zero-log", log: 0, x: 65, after: 101, ..base },
        Trade { name: "maximum-ratio", ratios: [u64::MAX; 4], ..base },
        Trade { name: "better-price", after: 229, ratios: [2, 1, 1, 1], ..base },
        Trade { name: "less-value", after: 163, exit: 18, ..base },
        Trade { name: "both-decrease", after: 99, exit: 17, ..base },
        Trade { name: "both-increase", y: 129, exit: 17, ..base },
        Trade { name: "disabled", ratios: [0, 0, 1, 1], exit: 17, ..base },
        Trade { name: "one-sided", ratios: [1, 1, 0, 0], ..base },
        Trade { name: "invalid-ratio", ratios: [1, 0, 1, 1], exit: 9, ..base },
        Trade { name: "concave", ratios: [1, 2, 1, 1], exit: 11, ..base },
        Trade { name: "empty-ratios", ratios: [0; 4], exit: 12, ..base },
        Trade { name: "invalid-log", log: 65, exit: 10, ..base },
    ];
    for (name, exit) in [
        ("shifted", 0),
        ("master-index", 21),
        ("master-hash", 21),
        ("bad-action", 7),
        ("short-data", 4),
        ("changed-asset", 16),
        ("changed-info", 16),
        ("missing-type", 13),
        ("nonempty-args", 5),
    ] {
        cases.push(Trade { name, exit, ..base });
    }
    let mut rows = vec![];
    for t in cases {
        eprintln!("{} original", t.name);
        let a = execute(reference, t);
        assert_eq!(a["group"]["exit"], t.exit, "{}", t.name);
        eprintln!("{} translated", t.name);
        let b = execute(candidate, t);
        assert_eq!(a["in"], b["in"]);
        assert_eq!(a["out"], b["out"]);
        assert_eq!(a["group"]["tx_bytes"], b["group"]["tx_bytes"]);
        rows.push(json!({"case":t.name,"data_before":a["in"],"data_after":a["out"],"free_before":t.x,"free_after":t.y,"upstream":a["group"],"cellscript":b["group"]}));
    }
    std::fs::create_dir_all("target").unwrap();
    std::fs::write("target/match.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let tracked = std::fs::read_to_string("docs/match.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&tracked).unwrap(), json!(rows));
}
