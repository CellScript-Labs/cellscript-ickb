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

#[path = "support/observation.rs"]
mod observation;
use observation::observe;

use ckb_testtool::{
    ckb_chain_spec::{OUTPUT_INDEX_DAO, build_genesis_type_id_script},
    ckb_types::core::{EpochNumberWithFraction, HeaderBuilder, HeaderView, ScriptHashType},
};
use std::fs;

const BASE_RATE: u64 = 10_000_000_000_000_000;
const DEPOSIT: u64 = 1554;
const AMOUNT: u64 = 100_000_000_000;
const DAO: &[u8] = include_bytes!("benchmarks/ickb_diff/original_binaries/dao");
const REFERENCE: &[u8] = include_bytes!("benchmarks/ickb_diff/original_binaries/owned_owner");

fn header(number: u64, epoch: u64, index: u64, length: u64, rate: u64) -> HeaderView {
    let mut dao = [0u8; 32];
    dao[8..16].copy_from_slice(&rate.to_le_bytes());
    HeaderBuilder::default().number(number).epoch(EpochNumberWithFraction::new(epoch, index, length)).dao(dao.pack()).build()
}

#[derive(Clone)]
enum Item {
    Request,
    Owner(i32),
    Other,
}
use Item::*;

fn layout(case: &str) -> Vec<Item> {
    match case {
        "forward" => vec![Owner(1), Request],
        "sparse" => vec![Owner(2), Other, Request],
        "ordered" => vec![Request, Request, Owner(-2), Owner(-2)],
        "reverse" => vec![Request, Request, Owner(-1), Owner(-3)],
        "duplicate" => vec![Request, Request, Owner(-2), Owner(-3)],
        "orphan" => vec![Request, Owner(-1), Request],
        "extra-owner" => vec![Request, Owner(-1), Owner(-2)],
        "zero-distance" => vec![Request, Owner(0)],
        "min-distance" => vec![Request, Owner(i32::MIN)],
        "max-distance" => vec![Request, Owner(i32::MAX)],
        "bad-output-lock" | "foreign-hash-type" => vec![Request, Owner(-1), Other],
        "batch-16" => (0..16).flat_map(|_| [Request, Owner(-1)]).collect(),
        _ => vec![Request, Owner(-1)],
    }
}

fn cell(lock: &packed::Script, ty: Option<&packed::Script>) -> packed::CellOutput {
    packed::CellOutput::new_builder().lock(lock.clone()).type_(ty.cloned().pack()).capacity(AMOUNT).build()
}

fn execute(elf: &[u8], name: &str, claim: bool, expected: i8) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let user = ctx.build_script(&aux, Bytes::new()).unwrap();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let args = if name == "nonempty-args" { Bytes::from_static(&[1]) } else { Bytes::new() };
    let pair = ctx.build_script_with_hash_type(&code, ScriptHashType::Data1, args).unwrap();
    let dao_code = ctx.create_cell(cell(&user, Some(&build_genesis_type_id_script(OUTPUT_INDEX_DAO))), Bytes::from_static(DAO));
    let dao = ctx.build_script(&dao_code, Bytes::new()).unwrap();
    assert_eq!(
        hex::encode(dao.calc_script_hash().as_slice()),
        "cc77c4deac05d68ab5b26828f0bf4565a8d73113d7bb7e92b8362b8a74e58e58"
    );
    let deposit = header(DEPOSIT, 35, 554, 1000, BASE_RATE);
    let withdrawn = header(2_000_610, 575, 610, 1100, BASE_RATE + 1_000_000);
    ctx.insert_header(deposit.clone());
    ctx.insert_header(withdrawn.clone());
    let mut builder = TransactionBuilder::default();
    if claim {
        builder = builder.header_dep(withdrawn.hash());
    }
    builder = builder.header_dep(deposit.hash());
    let mut items: Vec<_> = layout(name).into_iter().enumerate().collect();
    if claim && name == "permuted-inputs" {
        items.reverse();
    }
    let mut data = vec![];
    for (index, item) in items {
        let (output, payload) = match item {
            Owner(distance) => {
                let mut data = distance.to_le_bytes().to_vec();
                match name {
                    "trailing" => data.extend([0x51, 0x25]),
                    "empty" => data.clear(),
                    "short" => data.truncate(3),
                    _ => {}
                }
                (cell(if name == "both-roles" { &pair } else { &user }, Some(&pair)), data)
            }
            Request => {
                let ty = match name {
                    "no-dao" => None,
                    "other-type" => Some(&user),
                    _ => Some(&dao),
                };
                let mut data = DEPOSIT.to_le_bytes().to_vec();
                match name {
                    "deposit" => data.fill(0),
                    "short-request" => data.truncate(7),
                    "long-request" => data.push(1),
                    _ => {}
                }
                (cell(&pair, ty), data)
            }
            Other => {
                let lock = match name {
                    "bad-output-lock" | "foreign-hash-type" => {
                        let kind = if name == "foreign-hash-type" { ScriptHashType::Data2 } else { ScriptHashType::Data1 };
                        ctx.build_script_with_hash_type(&code, kind, Bytes::from_static(b"other")).unwrap()
                    }
                    _ => user.clone(),
                };
                (cell(&lock, None), vec![])
            }
        };
        data.push(hex::encode(&payload));
        let request = matches!(item, Request);
        let producer = if name == "foreign-outpoint" && matches!(item, Owner(_)) { 0x52 } else { 0x51 };
        let outpoint = packed::OutPoint::new([producer; 32].pack(), index as u32);
        let (input, bytes, payment, next) = if claim {
            (output, payload, cell(&user, None), vec![])
        } else {
            (cell(&user, request.then_some(&dao)), if request { vec![0; 8] } else { vec![] }, output, payload)
        };
        ctx.create_cell_with_out_point(outpoint.clone(), input, Bytes::from(bytes));
        if request {
            ctx.link_cell_with_block(outpoint.clone(), if claim { withdrawn.hash() } else { deposit.hash() }, 0);
        }
        let mut since = 0u64;
        let mut witness = Bytes::new();
        if request && claim {
            since = 0x2003e800000002f4;
            witness = packed::WitnessArgs::new_builder()
                .input_type(Some(Bytes::from(1u64.to_le_bytes().to_vec())).pack())
                .build()
                .as_bytes();
        }
        builder = builder
            .input(packed::CellInput::new_builder().previous_output(outpoint).since(since).build())
            .output(payment)
            .output_data(Bytes::from(next).pack())
            .witness(witness.pack());
    }
    let tx = ctx.complete_tx(builder.build());
    let role = if claim { ScriptGroupType::Lock } else { ScriptGroupType::Type };
    let observed = observe(&ctx, &tx, &pair, role, elf, expected == 0);
    assert_eq!(observed["exit"], expected, "{name} claim={claim}");
    let mut result =
        json!({"data":data,"group":observed,"witness_sha256":hex::encode(Sha256::digest(tx.data().witnesses().as_slice()))});
    if claim {
        let ty = observe(&ctx, &tx, &pair, ScriptGroupType::Type, elf, expected == 0);
        assert_eq!(ty["exit"], expected);
        result["other_group"] = ty;
    }
    result
}

#[test]
fn paired_withdrawals() {
    assert_eq!(hex::encode(Sha256::digest(DAO)), "704d2289f6b994ba30e36d3d25d4f882a78b7ab46e6e4934d911bf50abebe4ea");
    assert_eq!(hex::encode(Sha256::digest(REFERENCE)), "2d0ee2005e43adefc216f3036627d763c480cf6169b370b573a01bbf83131af4");
    let compiled = fs::read("target/artifacts/pair.elf").expect("run cargo run --locked");
    let meta: Value = serde_json::from_str(&fs::read_to_string("target/artifacts/pair.elf.meta.json").unwrap()).unwrap();
    let action = &meta["actions"][0];
    let expected: Value = serde_json::from_str(include_str!("../docs/pair-effects.json")).unwrap();
    assert_eq!(action["effects"], expected);
    let plan = action["proof_plan"].as_array().unwrap();
    assert_eq!(plan.len(), 17);
    assert!(plan.iter().all(|record| record["status"] == "ckb-runtime"));
    let mut rows = vec![];
    for claim in [false, true] {
        let mut cases = vec![
            ("canonical", 0),
            ("forward", 0),
            ("sparse", 0),
            ("ordered", 0),
            ("reverse", 0),
            ("trailing", 0),
            ("batch-16", 0),
            ("empty", 4),
            ("short", 4),
            ("nonempty-args", 5),
            ("no-dao", 6),
            ("other-type", 6),
            ("deposit", 6),
            ("short-request", 6),
            ("long-request", 6),
            ("both-roles", 7),
            ("duplicate", 8),
            ("orphan", 8),
            ("extra-owner", 8),
            ("zero-distance", 8),
            ("min-distance", 8),
            ("max-distance", 8),
        ];
        if claim {
            cases.extend([("permuted-inputs", 0), ("foreign-outpoint", 8)]);
        } else {
            cases.extend([("bad-output-lock", 5), ("foreign-hash-type", 0)]);
        }
        for (name, exit) in cases {
            eprintln!("claim={claim} {name}");
            let a = execute(REFERENCE, name, claim, exit);
            let b = execute(&compiled, name, claim, exit);
            assert_eq!(a["data"], b["data"]);
            assert_eq!(a["group"]["tx_bytes"], b["group"]["tx_bytes"]);
            assert_eq!(a["witness_sha256"], b["witness_sha256"]);
            rows.push(json!({"phase":if claim{"claim"}else{"request"},"case":name,"role":if claim{"Lock"}else{"Type"},
            "data":a["data"],"witness_sha256":a["witness_sha256"],"upstream":a["group"],"cellscript":b["group"],
            "claim_type":if claim{json!({"upstream":a["other_group"],"cellscript":b["other_group"]})}else{Value::Null}}));
        }
    }
    fs::write("target/pair.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let frozen = fs::read_to_string("docs/pair.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&frozen).unwrap(), json!(rows));
}
