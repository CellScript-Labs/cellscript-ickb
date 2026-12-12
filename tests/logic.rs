// SPDX-License-Identifier: MIT
//! Run iCKB Logic as a real Type, Lock or both. Keep DAO, xUDT and Owned-Owner
//! unchanged. Their decisions still matter to whole transaction verification.
#[allow(dead_code)]
#[path = "../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
#[path = "../.deps/cellscript/tests/support/cost_trace.rs"]
mod cost_trace;
#[path = "support/observation.rs"]
mod observation;

use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    ckb_chain_spec::{OUTPUT_INDEX_DAO, build_genesis_type_id_script},
    ckb_script::ScriptGroupType,
    ckb_types::{
        bytes::Bytes,
        core::{Capacity, EpochNumberWithFraction, HeaderBuilder, ScriptHashType, TransactionBuilder, TransactionView},
        packed,
        prelude::*,
    },
    context::Context,
};
use observation::observe;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;

const DAO: &[u8] = include_bytes!("benchmarks/ickb_diff/original_binaries/dao");
const OWNED: &[u8] = include_bytes!("benchmarks/ickb_diff/original_binaries/owned_owner");
const TOKEN: &[u8] = include_bytes!("benchmarks/ickb_diff/original_binaries/xudt");
const LOGIC: &[u8] = include_bytes!("benchmarks/ickb_diff/original_binaries/ickb_logic");
const VECTORS: &str = include_str!("ickb_diff/deposit_vectors.tsv");

const RATE: u64 = 10_000_000_000_000_000;
const MIN: u64 = 100_000_000_000;
const MAX: u64 = 100_000_000_000_000;
const NUMBER: u64 = 1554;

#[derive(Clone, Copy, Debug, serde::Serialize, PartialEq, Eq)]
enum Role {
    User,
    Logic,
    Dao,
    Xudt,
    Owner,
    ForeignToken,
    ForeignLock,
}

#[derive(Clone, serde::Serialize)]
struct Cell {
    lock: Role,
    ty: Option<Role>,
    extra: u64,
    data: Vec<u8>,
    rate: Option<u64>,
    omit_header: bool,
}

impl Cell {
    fn new(lock: Role, ty: Option<Role>, data: Vec<u8>, extra: u64) -> Self {
        Self { lock, ty, extra, data, rate: None, omit_header: false }
    }
    fn at(mut self, rate: u64) -> Self {
        self.rate = Some(rate);
        self
    }
    fn omitted(mut self) -> Self {
        self.omit_header = true;
        self
    }
    fn width(mut self, bytes: usize) -> Self {
        self.data.resize(bytes, 0x70);
        self
    }
}

fn deposit(amount: u64) -> Cell {
    Cell::new(Role::Logic, Some(Role::Dao), vec![0; 8], amount)
}

fn receipt(q: u32, amount: u64) -> Cell {
    Cell::new(Role::User, Some(Role::Logic), [q.to_le_bytes().as_slice(), &amount.to_le_bytes()].concat(), 0)
}

fn token(amount: u128) -> Cell {
    Cell::new(Role::User, Some(Role::Xudt), amount.to_le_bytes().to_vec(), 0)
}

fn request(amount: u64) -> Cell {
    Cell::new(Role::Owner, Some(Role::Dao), NUMBER.to_le_bytes().to_vec(), amount)
}

fn owner() -> Cell {
    Cell::new(Role::User, Some(Role::Owner), (-1i32).to_le_bytes().to_vec(), 0)
}

struct Case {
    name: String,
    inputs: Vec<Cell>,
    outputs: Vec<Cell>,
    exits: [i8; 2],
}

fn case(name: &str, inputs: Vec<Cell>, outputs: Vec<Cell>, exit: i8) -> Case {
    Case { name: name.into(), inputs, outputs, exits: [exit; 2] }
}

fn cases() -> Vec<Case> {
    let a = MIN;
    let b = 2 * a;
    let mut cases = vec![
        case("minimum", vec![], vec![deposit(a), receipt(1, a)], 0),
        case("maximum", vec![], vec![receipt(1, MAX), deposit(MAX)], 0),
        case("too-small", vec![], vec![deposit(a - 1), receipt(1, a - 1)], 7),
        case("too-big", vec![], vec![deposit(MAX + 1), receipt(1, MAX + 1)], 8),
        case("output-receipt-short", vec![], vec![deposit(a), receipt(1, a).width(11)], 4),
        case("output-receipt-tail", vec![], vec![deposit(a), receipt(1, a).width(19)], 0),
        case("zero-quantity-output", vec![], vec![deposit(a), receipt(0, a)], 9),
        case("wrong-total", vec![], vec![deposit(a), receipt(2, a)], 10),
        case("wrong-bucket", vec![], vec![deposit(a), receipt(1, b)], 10),
        case("zero-bucket", vec![], vec![receipt(1, 0), deposit(a)], 10),
        case("equal-total-and-value", vec![], vec![deposit(a), deposit(b), receipt(2, (a + b) / 2)], 10),
        case("permuted-buckets", vec![], vec![receipt(2, b), deposit(a), deposit(b), receipt(1, a), deposit(b)], 0),
        case("swapped-counts", vec![], vec![receipt(1, b), deposit(a), deposit(b), receipt(2, a), deposit(b)], 10),
        case("split-receipt", vec![], vec![receipt(1, a), deposit(a), receipt(1, a), deposit(a)], 0),
        case("missing-dao", vec![], vec![Cell { ty: None, ..deposit(a) }, receipt(1, a)], 6),
        case("dao-short", vec![], vec![deposit(a).width(7), receipt(1, a)], 6),
        case("dao-tail", vec![], vec![deposit(a).width(9), receipt(1, a)], 6),
        case("withdrawal-data", vec![], vec![Cell { data: NUMBER.to_le_bytes().to_vec(), ..deposit(a) }, receipt(1, a)], 6),
        case("nonempty-logic-args", vec![], vec![deposit(a), receipt(1, a)], 5),
        case("nonempty-output-lock", vec![], vec![Cell { lock: Role::ForeignLock, ..deposit(a) }, receipt(1, a)], 5),
        case("input-receipt-short", vec![receipt(1, a).width(11).at(RATE)], vec![token(a.into())], 4),
        case("zero-quantity-input", vec![receipt(0, a).at(RATE)], vec![token(0)], 0),
        case("receipt-and-token-tail", vec![receipt(1, a).width(13).at(RATE)], vec![token(a.into()).width(17)], 0),
        case("short-token", vec![receipt(1, a).at(RATE)], vec![token(a.into()).width(15)], 4),
        case(
            "foreign-token",
            vec![receipt(1, a).at(RATE)],
            vec![Cell { ty: Some(Role::ForeignToken), ..token(a.into()) }],
            11,
        ),
        case("over-limit", vec![receipt(1, a).at(RATE)], vec![token(1u128 << 64)], 12),
        case("u64-max", vec![token(u64::MAX.into())], vec![token(u64::MAX.into()), receipt(1, a), deposit(a)], 0),
        case("wide-input", vec![token(1u128 << 64)], vec![token(u64::MAX.into()), token(1), receipt(1, a), deposit(a)], 0),
        case("two-rates", vec![receipt(1, a).at(RATE), receipt(1, b).at(2 * RATE)], vec![token(b.into())], 0),
        case("mispriced-second", vec![receipt(1, a).at(RATE), receipt(1, b).at(2 * RATE)], vec![token((a + b).into())], 11),
        case("per-deposit-discount", vec![receipt(2, MAX).at(RATE)], vec![token(182_000_000_000_000)], 0),
        case("under-mint", vec![receipt(1, a).at(RATE)], vec![token((a - 1).into())], 11),
        case("zero-rate", vec![receipt(1, a).at(0)], vec![token(a.into())], -1),
        Case { exits: [2, 46], ..case("missing-header", vec![receipt(1, a).at(RATE).omitted()], vec![token(a.into())], 2) },
        Case {
            exits: [2, 46],
            ..case(
                "missing-second",
                vec![receipt(1, a).at(RATE), receipt(1, b).at(2 * RATE).omitted()],
                vec![token(b.into())],
                2,
            )
        },
        case("burn", vec![deposit(a).at(RATE), token(a.into())], vec![request(a), owner()], 0),
        case("under-burn", vec![deposit(a).at(RATE), token((a - 1).into())], vec![request(a), owner()], 11),
        case("priced-burn", vec![deposit(b).at(2 * RATE), token(a.into())], vec![request(b), owner()], 0),
        case("offset-receipt", vec![deposit(a).at(RATE), receipt(1, a).at(RATE)], vec![request(a), owner()], 0),
    ];
    // These arithmetic stress inputs are synthetic. They exercise the three
    // overflow points of the upstream fuzz/reach.rs test independently.
    for (name, inputs, value) in [
        ("overflow-incoming", vec![receipt(1, a).at(RATE), token(1 << 127), token(1 << 127)], u128::from(a)),
        ("overflow-balance", vec![receipt(1, a).at(RATE), token(u128::MAX - u128::from(a) + 2)], 1),
        ("overflow-receipt", vec![receipt(u32::MAX, u64::MAX).at(1)], 1),
    ] {
        cases.push(Case { exits: [-1, 49], ..case(name, inputs, vec![token(value)], -1) });
    }
    for (name, extra) in [("mixed", 0), ("mixed-over-mint", 1)] {
        cases.push(case(
            name,
            vec![deposit(a).at(RATE), receipt(1, b).at(RATE), token(a.into())],
            vec![request(a), owner(), deposit(b), receipt(1, b), token(u128::from(b) + extra)],
            if extra == 0 { 0 } else { 11 },
        ));
    }
    let mut outputs = vec![deposit(a); 12];
    outputs.push(receipt(12, a));
    cases.push(case("batch-aggregate", vec![], outputs, 0));
    // Matched shapes have the same output count, data lengths and transaction size.
    for n in [2, 4, 8, 12, 24] {
        for (tag, distinct) in [("shared", false), ("distinct", true)] {
            let amounts = (0..n).map(|i| a + if distinct { i } else { 0 }).collect::<Vec<_>>();
            let mut outputs = amounts.iter().copied().map(deposit).collect::<Vec<_>>();
            outputs.extend(amounts.iter().rev().map(|&amount| receipt(1, amount)));
            cases.push(case(&format!("batch-{tag}-{n}"), vec![], outputs, 0));
        }
    }
    // Exhaust every receipt permutation for four distinct deposit amounts.
    for i in 0..4 {
        for j in (0..4).filter(|&j| j != i) {
            for k in (0..4).filter(|&k| k != i && k != j) {
                let order = [i, j, k, 6 - i - j - k];
                if order == [3, 2, 1, 0] {
                    continue; // Already exercised by batch-distinct-4.
                }
                let mut outputs = (0..4).map(|n| deposit(a + n)).collect::<Vec<_>>();
                outputs.extend(order.map(|n| receipt(1, a + n)));
                cases.push(case(&format!("permutation-{i}{j}{k}{}", order[3]), vec![], outputs, 0));
            }
        }
    }
    // Keep the balanced shapes at constant width. The missing case
    // deliberately removes the last receipt.
    for (name, exit) in [("forward", 0), ("interleaved", 0), ("shuffled", 0), ("missing", 10), ("equal-sum", 10)] {
        let mut outputs = vec![];
        for n in 0..12 {
            outputs.push(deposit(a + n));
            if name == "interleaved" {
                outputs.push(receipt(1, a + n));
            }
        }
        if name != "interleaved" {
            for n in 0..12 {
                let key = match (name, n) {
                    ("missing", 11) => continue,
                    ("shuffled", _) => n * 5 % 12,
                    ("equal-sum", 4) => 5,
                    ("equal-sum", 7) => 6,
                    _ => n,
                };
                outputs.push(receipt(1, a + key));
            }
        }
        cases.push(case(&format!("batch-{name}-12"), vec![], outputs, exit));
    }
    for (name, vouchers, exit) in [
        ("aggregate-forward", vec![receipt(3, a), receipt(2, b)], 0),
        ("aggregate-reverse", vec![receipt(2, b), receipt(3, a)], 0),
        ("aggregate-split", vec![receipt(1, b), receipt(2, a), receipt(1, b), receipt(1, a)], 0),
        ("aggregate-wrong-bucket", vec![receipt(2, a), receipt(3, b)], 10),
        ("aggregate-missing", vec![receipt(3, a)], 10),
        ("aggregate-max-quantity", vec![receipt(u32::MAX, a), receipt(2, b)], 10),
    ] {
        let mut outputs = vec![deposit(a), deposit(a), deposit(a), deposit(b), deposit(b)];
        outputs.extend(vouchers);
        cases.push(case(name, vec![], outputs, exit));
    }
    cases.push(case("untagged-receipt", vec![], vec![deposit(a), Cell { ty: None, ..receipt(1, b) }, receipt(1, a)], 0));
    // The archival TSV repeats the genesis soft-cap row. Retain its original
    // line numbering and execute each unique request once per mint amount.
    let mut queries = std::collections::BTreeSet::new();
    for (i, row) in VECTORS.lines().enumerate() {
        if !queries.insert(row) {
            continue;
        }
        let [rate, amount, expected]: [&str; 3] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let amount = amount.parse().unwrap();
        let rate = rate.parse().unwrap();
        let expected = expected.parse::<u128>().unwrap();
        for (tag, delta) in [("exact", 0), ("plus-one", 1)] {
            cases.push(case(
                &format!("conversion-{}-{tag}", i + 1),
                vec![receipt(1, amount).at(rate)],
                vec![token(expected + delta)],
                if delta == 0 { 0 } else { 11 },
            ));
        }
    }
    assert_eq!(queries.len(), 23);
    cases
}

fn build(elf: &[u8], case: &Case) -> (Context, TransactionView, packed::Script, packed::Script, Value) {
    let mut ctx = Context::new_with_deterministic_rng();
    let aux = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let user = ctx.build_script(&aux, Bytes::new()).unwrap();
    let scripts = [elf, OWNED, TOKEN].map(|bytes| ctx.deploy_cell(Bytes::copy_from_slice(bytes)));
    let [logic_code, owner_code, token_code] = scripts;
    let data1 = ScriptHashType::Data1;
    let logic_args = if case.name == "nonempty-logic-args" { Bytes::from_static(&[1]) } else { Bytes::new() };
    let logic = ctx.build_script_with_hash_type(&logic_code, data1, logic_args).unwrap();
    let foreign_lock = ctx.build_script_with_hash_type(&logic_code, data1, Bytes::from_static(&[2])).unwrap();
    let owner = ctx.build_script_with_hash_type(&owner_code, data1, Bytes::new()).unwrap();
    let args = [logic.calc_script_hash().as_slice(), &[0, 0, 0, 128]].concat();
    let xudt = ctx.build_script_with_hash_type(&token_code, data1, args.into()).unwrap();
    let foreign = ctx.build_script_with_hash_type(&token_code, data1, vec![0; 36].into()).unwrap();
    assert_eq!(hex::encode(xudt.code_hash().as_slice()), "50bd8d6680b8b9cf98b73f3c08faf8b2a21914311954118ad6609be6e78a1b95");
    let dao_code = packed::OutPoint::new([0x77; 32].pack(), 0);
    let dao_cell = packed::CellOutput::new_builder()
        .lock(user.clone())
        .type_(Some(build_genesis_type_id_script(OUTPUT_INDEX_DAO)).pack())
        .capacity(MAX)
        .build();
    ctx.create_cell_with_out_point(dao_code.clone(), dao_cell, Bytes::from_static(DAO));
    let dao = ctx.build_script(&dao_code, Bytes::new()).unwrap();
    assert_eq!(
        hex::encode(dao.calc_script_hash().as_slice()),
        "cc77c4deac05d68ab5b26828f0bf4565a8d73113d7bb7e92b8362b8a74e58e58"
    );
    let script = |role| {
        match role {
            Role::User => &user,
            Role::Logic => &logic,
            Role::Dao => &dao,
            Role::Xudt => &xudt,
            Role::Owner => &owner,
            Role::ForeignToken => &foreign,
            Role::ForeignLock => &foreign_lock,
        }
        .clone()
    };
    let materialize = |item: &Cell| {
        let cell = packed::CellOutput::new_builder().lock(script(item.lock)).type_(item.ty.map(script).pack()).build();
        let used = cell.occupied_capacity(Capacity::bytes(item.data.len()).unwrap()).unwrap().as_u64();
        cell.as_builder().capacity(used.checked_add(item.extra).unwrap()).build()
    };
    let mut builder = TransactionBuilder::default();
    let mut remaining = 0u64;
    let mut projection = vec![];
    let sponsor = Cell::new(Role::User, None, vec![], 32 * MAX);
    for (i, input) in case.inputs.iter().chain([&sponsor]).enumerate() {
        let cell = materialize(input);
        let amount = u64::from(cell.capacity());
        remaining += amount;
        projection.push(json!(["input", input, amount]));
        let point = packed::OutPoint::new([(i + 1) as u8; 32].pack(), 0);
        ctx.create_cell_with_out_point(point.clone(), cell, Bytes::copy_from_slice(&input.data));
        if let Some(rate) = input.rate {
            let mut fields = [0; 32];
            fields[8..16].copy_from_slice(&rate.to_le_bytes());
            let header = HeaderBuilder::default()
                .number(NUMBER + i as u64)
                .epoch(EpochNumberWithFraction::new(35, 554 + i as u64, 1000))
                .dao(fields.pack())
                .build();
            ctx.insert_header(header.clone());
            ctx.link_cell_with_block(point.clone(), header.hash(), 0);
            if !input.omit_header {
                builder = builder.header_dep(header.hash());
            }
        }
        builder =
            builder.input(packed::CellInput::new_builder().previous_output(point).build()).witness(Bytes::new().pack());
    }
    for output in &case.outputs {
        let cell = materialize(output);
        let amount = u64::from(cell.capacity());
        remaining = remaining.checked_sub(amount).unwrap();
        projection.push(json!(["output", output, amount]));
        builder = builder.output(cell).output_data(Bytes::copy_from_slice(&output.data).pack());
    }
    let change = remaining.checked_sub(10_000).unwrap();
    assert!(change >= MIN);
    builder = builder
        .output(packed::CellOutput::new_builder().lock(user).capacity(change).build())
        .output_data(Bytes::new().pack());
    let tx = ctx.complete_tx(builder.build());
    let witness = hex::encode(Sha256::digest(tx.data().witnesses().as_slice()));
    let deps = tx
        .cell_deps()
        .into_iter()
        .map(|dep| {
            let p = dep.out_point();
            if p == logic_code {
                return "logic".to_string();
            }
            hex::encode(Sha256::digest(ctx.get_cell(&p).unwrap().1))
        })
        .collect::<Vec<_>>();
    let normalized = json!({
        "cells":projection, "change":change,
        "logic_args":hex::encode(logic.args().raw_data()),
        "headers":hex::encode(tx.data().raw().header_deps().as_slice()),
        "witness_sha256":witness, "dependencies":deps
    });
    (ctx, tx, logic, dao, normalized)
}

fn execute(elf: &[u8], case: &Case, expected: i8) -> Value {
    let (ctx, tx, logic, _, normalized) = build(elf, case);
    let spends = case.inputs.iter().any(|c| c.lock == Role::Logic);
    let typed = case.inputs.iter().chain(&case.outputs).any(|c| c.ty == Some(Role::Logic));
    assert!(spends || typed);
    let group = |role| {
        let v = observe(&ctx, &tx, &logic, role, elf, expected == 0);
        assert_eq!(v["exit"], expected, "{}", case.name);
        v
    };
    let primary = group(if spends { ScriptGroupType::Lock } else { ScriptGroupType::Type });
    let second = (spends && typed).then(|| group(ScriptGroupType::Type));
    let whole = ctx.verify_tx(&tx, 100_000_000).ok();
    assert_eq!(whole.is_some(), expected == 0);
    json!({"group":primary,"second":second,"whole_cycles":whole,"normalized":normalized})
}

#[test]
fn paired_logic() {
    replay(cases(), 136, "logic");
}

#[test]
fn paired_bucket_edges() {
    let mut cases = vec![];
    for n in [31u64, 32, 33] {
        for (tag, exit) in [("shuffled", 0), ("wrong", 10)] {
            // Four equal deposits use a single quantity-four receipt. All
            // 33 deposits and their receipts then fit in 64 outputs with change.
            let mut outputs = vec![deposit(MIN); 4];
            outputs.extend((4..n).map(|i| deposit(MIN + i)));
            outputs.push(receipt(4, MIN));
            for i in 0..n - 4 {
                let key = match (tag, 4 + i * 5 % (n - 4)) {
                    ("wrong", 4) => 5,
                    ("wrong", 7) => 6,
                    (_, key) => key,
                };
                outputs.push(receipt(1, MIN + key));
            }
            cases.push(case(&format!("edge-{tag}-{n}"), vec![], outputs, exit));
        }
        // One receipt covers multiple units and reaches or crosses the vector limit.
        let mut outputs = vec![deposit(MIN + 1)];
        outputs.extend(vec![deposit(MIN); n as usize - 1]);
        outputs.extend([receipt(1, MIN + 1), receipt(n as u32 - 1, MIN)]);
        cases.push(case(&format!("edge-aggregated-{n}"), vec![], outputs, 0));
    }
    for (tag, reverse) in [("forward", false), ("reverse", true)] {
        let mut outputs = vec![deposit(MIN); 4];
        outputs.extend((4..33).map(|i| deposit(MIN + i)));
        let mut receipts = vec![receipt(4, MIN)];
        receipts.extend((4..33).map(|i| receipt(1, MIN + i)));
        if reverse {
            receipts.reverse();
        }
        outputs.extend(receipts);
        cases.push(case(&format!("edge-{tag}-33"), vec![], outputs, 0));
    }
    replay(cases, 11, "logic-edges");
}

fn profile() -> (Vec<u8>, &'static str, &'static str) {
    if let Some(path) = std::env::var_os("ICKB_LOGIC_NO_INLINE_ELF") {
        fs::create_dir_all("target/logic-no-inline").unwrap();
        (fs::read(path).unwrap(), "docs/logic-no-inline", "target/logic-no-inline")
    } else {
        (fs::read("target/artifacts/logic.elf").expect("run cargo run --locked"), "docs", "target")
    }
}

fn replay(scenarios: Vec<Case>, expected_count: usize, snapshot: &str) {
    for (bytes, sha256) in [
        (LOGIC, "895fb68f8e549c45dbed5555d602396419428d67b394bd45b677c7b4d92cd9b7"),
        (DAO, "704d2289f6b994ba30e36d3d25d4f882a78b7ab46e6e4934d911bf50abebe4ea"),
        (TOKEN, "e9b92e5783f692f6ee99ca20eeda5f3da282e0f4010eb4fbd3db4e3058239349"),
        (OWNED, "2d0ee2005e43adefc216f3036627d763c480cf6169b370b573a01bbf83131af4"),
        (VECTORS.as_bytes(), "69fb88ce02f40ddf550bb3b367fb7c3aedf06bf135c339f7d3c973eecff8563e"),
    ] {
        assert_eq!(hex::encode(Sha256::digest(bytes)), sha256);
    }
    let (compiled, snapshots, results) = profile();
    let mut fixtures = std::collections::BTreeSet::new();
    let mut rows = vec![];
    for c in scenarios {
        eprintln!("{}", c.name);
        assert_eq!(c.exits[0] == 0, c.exits[1] == 0);
        let a = execute(LOGIC, &c, c.exits[0]);
        let b = execute(&compiled, &c, c.exits[1]);
        assert_eq!(a["normalized"], b["normalized"]);
        assert_eq!(a["group"]["tx_bytes"], b["group"]["tx_bytes"]);
        assert_eq!(a["second"].is_null(), b["second"].is_null());
        let hash = hex::encode(Sha256::digest(serde_json::to_vec(&a["normalized"]).unwrap()));
        assert!(fixtures.insert(hash.clone()), "repeated fixture {}", c.name);
        let role = if c.inputs.iter().any(|cell| cell.lock == Role::Logic) { "Lock" } else { "Type" };
        let secondary =
            if a["second"].is_null() { Value::Null } else { json!({"upstream": a["second"], "cellscript": b["second"]}) };
        rows.push(json!({
            "case": c.name, "role": role, "fixture_sha256": hash,
            "upstream": a["group"], "cellscript": b["group"],
            "type_group": secondary,
            "transaction_cycles": {"upstream": a["whole_cycles"], "cellscript": b["whole_cycles"]}
        }));
    }
    assert_eq!(fixtures.len(), expected_count);
    fs::write(format!("{results}/{snapshot}.json"), serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let frozen = fs::read_to_string(format!("{snapshots}/{snapshot}.json")).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&frozen).unwrap(), json!(rows));
}

// The DAO group has its own output-count rule. Keep these rows separate
// from the cases where the Logic group and script-verifier verdicts agree.
#[test]
fn dao_output_limit() {
    let (compiled, snapshots, results) = profile();
    let mut rows = vec![];
    for count in [64, 65] {
        let mut outputs = vec![deposit(MIN); 32];
        if count == 64 {
            outputs.push(receipt(2, MIN));
            outputs.extend(vec![receipt(1, MIN); 30]);
        } else {
            outputs.extend(vec![receipt(1, MIN); 32]);
        }
        let fixture = case("dao-limit", vec![], outputs, 0);
        let run = |elf: &[u8]| {
            let (ctx, tx, logic, dao, normalized) = build(elf, &fixture);
            assert_eq!(tx.outputs().len(), count);
            let measure = |script: &packed::Script, program: &[u8], exit: i8| {
                let result = cost_trace::measure(&ctx, &tx, script, ScriptGroupType::Type, 100_000_000);
                assert_eq!(result.status, "measured", "{:?}", result.unavailable_reason);
                assert_eq!(result.exit_code, Some(exit));
                let [vm] = result.vms.as_slice() else { panic!("expected one VM") };
                assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(program)));
                json!({"elf_sha256":vm.program_sha256,"exit":exit,"group_cycles":result.authoritative_cycles.unwrap(),
                    "stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes})
            };
            let whole = ctx.verify_tx(&tx, 100_000_000);
            assert_eq!(whole.is_ok(), count == 64);
            let measured = json!({
                "logic":measure(&logic,elf,0), "dao":measure(&dao,DAO,if count==64 {0}else{-18}),
                "transaction_cycles":whole.ok(),"tx_bytes":tx.data().as_slice().len()
            });
            (normalized, measured)
        };
        let (reference, upstream) = run(LOGIC);
        let (translated, cellscript) = run(&compiled);
        assert_eq!(reference, translated);
        assert_eq!(upstream["tx_bytes"], cellscript["tx_bytes"]);
        let hash = hex::encode(Sha256::digest(serde_json::to_vec(&reference).unwrap()));
        rows.push(json!({"outputs":count,"fixture_sha256":hash,"upstream":upstream,"cellscript":cellscript}));
    }
    fs::write(format!("{results}/logic-dao.json"), serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    let frozen = fs::read_to_string(format!("{snapshots}/logic-dao.json")).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&frozen).unwrap(), json!(rows));
}
