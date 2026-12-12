// SPDX-License-Identifier: MIT
//! Offline signed receipt verification with the original genesis system scripts.
use super::*;
use crate::costs::{
    cost_measurement::{CycleObservation, measure_group},
    insert, unpack,
};
use crate::receipts::verify_signature;
use ckb_testtool::{ckb_chain_spec::ChainSpec, ckb_script::ScriptGroupType, context::Context as Vm};
use ckb_types::core::{BlockBuilder, HeaderView, TransactionView};

use crate::costs::cost_trace;

const LIMIT: u64 = 100_000_000;

fn genesis(root: &Path, network: &Value, run: &Value) -> Result<Vm> {
    let path = root.join(".deps/ckb/test/template/specs/integration.toml");
    let resource = serde_json::from_value(json!({"file":path}))?;
    let genesis = ChainSpec::load_from(&resource)
        .and_then(|spec| spec.build_genesis())
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    ensure!(network == &json!({"chain_id":"ckb_integration_test","genesis_hash":hex0x(genesis.hash().as_slice())}));
    let mut vm = Vm::new_with_deterministic_rng();
    let transactions = genesis.transactions();
    ensure!(transactions.len() == 2);
    for (i, tx) in transactions.iter().enumerate() {
        let hash = hex0x(tx.hash().as_slice());
        ensure!(run[["genesis_cellbase", "genesis_dep_groups"][i]] == hash);
        for (index, (cell, bytes)) in tx.outputs_with_data_iter().enumerate() {
            if i == 0 && index == 2 {
                ensure!(run["dao_sha256"] == sha256_hex(&bytes));
                ensure!(bytes.as_ref() == fs::read(root.join(ORIGINALS).join("dao"))?);
            }
            vm.create_cell_with_out_point(packed::OutPoint::new(tx.hash(), index as u32), cell, bytes);
        }
    }
    Ok(vm)
}

fn block(receipt: &Value, tx: &TransactionView) -> Result<HeaderView> {
    let status = &receipt["status"];
    let raw = &receipt["header"];
    let header: HeaderView = serde_json::from_value::<ckb_jsonrpc_types::HeaderView>(raw.clone())?.into();
    ensure!(raw["hash"] == hex0x(header.hash().as_slice()));
    ensure!(status["block_hash"] == raw["hash"] && status["block_number"] == raw["number"]);
    ensure!(status["status"] == "committed" && status["tx_index"] == "0x1");
    let rpc: ckb_jsonrpc_types::TransactionView = serde_json::from_value(receipt["cellbase"].clone())?;
    let cellbase: packed::Transaction = rpc.inner.into();
    ensure!(receipt["cellbase"]["hash"] == hex0x(cellbase.calc_tx_hash().as_slice()));
    let cellbase = cellbase.into_view();
    ensure!(cellbase.is_cellbase() && receipt["cellbase"]["inputs"][0]["since"] == raw["number"]);
    let block = BlockBuilder::default().transaction(cellbase).transaction(tx.clone()).build();
    ensure!(block.transactions_root() == header.transactions_root());
    Ok(header)
}

fn replay_groups(vm: &Vm, name: &str, receipt: &Value, tx: &TransactionView) -> Result<()> {
    let total = vm.verify_tx(tx, LIMIT)?;
    ensure!(receipt["cycles"] == format!("0x{total:x}"));
    let mut costs = Vec::new();
    let mut inputs = Vec::new();
    let mut locks = Vec::new();
    for input in tx.inputs() {
        let cell = vm.get_cell(&input.previous_output()).context("parent cell")?.0;
        if !locks.contains(&cell.lock()) {
            locks.push(cell.lock());
        }
        inputs.push(cell);
    }
    let mut types = Vec::new();
    for cell in inputs.into_iter().chain(tx.outputs()) {
        if let Some(script) = cell.type_().to_opt()
            && !types.contains(&script)
        {
            types.push(script);
        }
    }
    let groups =
        locks.iter().map(|s| (s, ScriptGroupType::Lock)).chain(types.iter().map(|s| (s, ScriptGroupType::Type)));
    for (script, role) in groups {
        let measured = measure_group(vm, tx, script, role, LIMIT);
        let CycleObservation::Measured { cycles, exit_code: 0 } = measured.observation else {
            bail!("unexpected {name} group result {measured:?}");
        };
        costs.push(cycles);
    }
    ensure!(costs.iter().sum::<u64>() == total);
    eprintln!("{name} {} {costs:?} = {total}", receipt["tx_hash"]);
    Ok(())
}

fn measure_logic(vm: &Vm, tx: &TransactionView, contract: &Value, step: &str, elf: &[u8]) -> Result<()> {
    let script: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(contract.clone())?.into();
    let role = if step == "withdrawal" { ScriptGroupType::Lock } else { ScriptGroupType::Type };
    let trace = cost_trace::measure(vm, tx, &script, role, LIMIT);
    ensure!(trace.status == "measured" && trace.exit_code == Some(0), "{:?}", trace.unavailable_reason);
    let [machine] = trace.vms.as_slice() else { bail!("expected one Logic VM") };
    ensure!(sha256_hex(elf) == format!("0x{}", machine.program_sha256));
    let observation = json!({
        "step":step, "role":if step == "withdrawal" { "lock" } else { "type" },
        "tx_hash":hex0x(tx.hash().as_slice()),"script_hash":hex0x(script.calc_script_hash().as_slice()),
        "elf_sha256":sha256_hex(elf),"elf_bytes":elf.len(),"deployment_ckb":elf.len()+100,
        "cycles":trace.authoritative_cycles.context("missing Logic group cycles")?,
        "stack_bytes":machine.observed_stack_bytes,"touched_guest_page_bytes":machine.touched_guest_page_bytes
    });
    eprintln!("LOGIC_GROUP {observation}");
    Ok(())
}

fn verify(report: &Value, translated: bool, trial: Trial) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().context("root")?;
    let run = &report[if translated { "cellscript" } else { "original" }];
    let mut vm = genesis(root, &report["network"], run)?;
    let code = binaries(root, translated, trial)?;
    let deploy = &run["deployment"];
    let deposit = &run["deposit"];
    let mint = &run["mint"];
    let transfer = &run["transfer"];
    let mut raw = deploy["tx"].clone();
    ensure!(raw["outputs"].as_array().context("outputs")?.len() == 4);
    for (i, bytes) in code.iter().enumerate() {
        ensure!(run["code_sha256"][i] == sha256_hex(bytes) && raw["outputs_data"][i].is_null());
        ensure!(raw["outputs"][i] == output((bytes.len() as u64 + 100) * SHANNONS, &always_success_lock("0x")));
        raw["outputs_data"][i] = json!(hex0x(bytes));
    }
    let wallet = &raw["outputs"][2]["lock"];
    ensure!(raw["outputs"][2] == output(DEPOSIT + RECEIPT, wallet));
    ensure!(raw["outputs"][3]["lock"] == *wallet);
    let mut height = block(deploy, &insert(&mut vm, &raw, deploy)?.into_view())?.number();
    let cellbase = run["genesis_cellbase"].as_str().context("cellbase")?;
    let groups = run["genesis_dep_groups"].as_str().context("deps")?;
    let contracts = Contracts::new(deploy, &code[0], cellbase, groups, trial)?;
    let recipient = &transfer["tx"]["outputs"][0]["lock"];
    ensure!(recipient != wallet && recipient["code_hash"] == SECP && recipient["hash_type"] == "data");
    ensure!(decode_hex(recipient["args"].as_str().context("token receiver")?)?.len() == 20);
    let (rate, amount) = conversion(deposit)?;
    let (expected_rate, expected_units) = (rate.to_string(), amount.to_string());
    ensure!(run["accumulated_rate"].as_str() == Some(expected_rate.as_str()));
    ensure!(run["units"].as_str() == Some(expected_units.as_str()));
    let steps = [
        ("deposit", deposit, contracts.deposit(deploy, 1)?, deploy, 2),
        ("mint", mint, contracts.mint(deposit, amount)?, deposit, 1),
        ("transfer", transfer, contracts.transfer(mint, recipient, amount)?, mint, 0),
    ];
    for (name, receipt, mut expected, source, index) in steps {
        expected["witnesses"] = receipt["tx"]["witnesses"].clone();
        ensure!(expected == receipt["tx"]);
        let tx = insert(&mut vm, &expected, receipt)?.into_view();
        let header = block(receipt, &tx)?;
        ensure!(header.number() > height);
        height = header.number();
        verify_signature(receipt, 0, source, index)?;
        replay_groups(&vm, name, receipt, &tx)?;
        if trial == Trial::DualData2 && name != "transfer" {
            measure_logic(&vm, &tx, &contracts.logic, name, &code[0])?;
        }
        vm.insert_header(header.clone());
        for i in 0..tx.outputs().len() {
            vm.link_cell_with_block(packed::OutPoint::new(tx.hash(), i as u32), header.hash(), 1);
        }
    }
    let other = binaries(root, !translated, trial)?;
    let mut cross = contracts.mint(deposit, amount)?;
    cross["outputs"][0]["type"] = Contracts::new(deploy, &other[0], cellbase, groups, trial)?.token;
    let mut missing = contracts.mint(deposit, amount)?;
    missing["header_deps"] = json!([]);
    let logic = ckb_hash_hex(&code[0]);
    let mut controls = vec![
        (contracts.deposit(deploy, 1)?, deploy, 2, "Inputs[0].Lock", SECP, -2),
        (contracts.deposit(deploy, 2)?, deploy, 2, "Outputs[1].Type", &logic, 10),
        (contracts.mint(deposit, amount)?, deposit, 1, "Inputs[0].Lock", SECP, -2),
        (missing, deposit, 1, "Inputs[0].Type", &logic, if translated { 46 } else { 2 }),
        (contracts.mint(deposit, amount + 1)?, deposit, 1, "Inputs[0].Type", &logic, 11),
        if script_hash(&contracts.logic)? < script_hash(&cross["outputs"][0]["type"])? {
            (cross, deposit, 1, "Inputs[0].Type", &logic, 11)
        } else {
            (cross, deposit, 1, "Outputs[0].Type", XUDT_CODE, -52)
        },
        (contracts.transfer(mint, recipient, amount)?, mint, 0, "Inputs[0].Lock", SECP, -2),
        (contracts.transfer(mint, recipient, amount + 1)?, mint, 0, "Inputs[0].Type", XUDT_CODE, -52),
    ];
    if let Some(request) = run.get("withdrawal") {
        let unsigned = contracts.withdraw(deposit, transfer)?;
        let mut expected = unsigned.clone();
        expected["witnesses"][1] = request["tx"]["witnesses"][1].clone();
        ensure!(expected == request["tx"]);
        let tx = insert(&mut vm, &expected, request)?.into_view();
        let prepared = block(request, &tx)?;
        ensure!(prepared.number() > height);
        verify_signature(request, 1, transfer, 0)?;
        replay_groups(&vm, "withdrawal", request, &tx)?;
        if trial == Trial::DualData2 {
            measure_logic(&vm, &tx, &contracts.logic, "withdrawal", &code[0])?;
        }
        if trial.redeems() {
            vm.insert_header(prepared.clone());
            vm.link_cell_with_block(packed::OutPoint::new(tx.hash(), 0), prepared.hash(), 1);
            verify_redemption(&mut vm, &contracts, deposit, request, &run["redemption"])?;
        }
        let mut short = unsigned.clone();
        short["outputs"][1]["type"] = contracts.token.clone();
        short["outputs_data"][1] = json!(hex0x(&1u128.to_le_bytes()));
        let mut missing = unsigned.clone();
        missing["header_deps"] = json!([]);
        let mut wrong_lock = unsigned.clone();
        wrong_lock["outputs"][0]["lock"] = contracts.logic.clone();
        controls.extend([
            (unsigned, transfer, 0, "Inputs[1].Lock", SECP, -2),
            (short, transfer, 0, "Inputs[0].Lock", &logic, 11),
            (missing, transfer, 0, "Inputs[0].Lock", &logic, if translated { 46 } else { 2 }),
            (wrong_lock, transfer, 0, "Inputs[0].Lock", &logic, 6),
        ]);
    }
    ensure!(run["rejected"].as_array().context("controls")?.len() == controls.len());
    for (i, (mut expected, source, index, group, hash, exit)) in controls.into_iter().enumerate() {
        let control = &run["rejected"][i];
        if hash != SECP {
            let signer = expected["inputs"].as_array().context("inputs")?.len() - 1;
            expected["witnesses"][signer] = control["tx"]["witnesses"][signer].clone();
            verify_signature(control, signer, source, index)?;
        }
        ensure!(expected == control["tx"]);
        ensure!(control["status"] == "rejected" && control["matched_expected"] == true);
        ensure!(control["expected"] == json!({"data_hash":hash,"source":group,"error_code":exit}));
        let error = vm.verify_tx(&unpack(&expected)?.into_view(), LIMIT).expect_err("control was accepted").to_string();
        for text in [&error, control["reason"].as_str().context("reason")?] {
            ensure!(
                text.contains(group) && text.contains(&hash[2..]) && text.contains(&format!("error code {exit} ")),
                "{text}"
            );
        }
    }
    Ok(())
}

fn check(report: &Value, trial: Trial) -> Result<()> {
    for arm in ["original", "cellscript"] {
        ensure!(report[arm].get("withdrawal").is_some() == (trial != Trial::Transfer));
        ensure!(report[arm].get("redemption").is_some() == trial.redeems());
    }
    ensure!(report["revision"] == include_str!("../ckb.rev").trim());
    ensure!(report["original"]["units"] == report["cellscript"]["units"]);
    if trial.redeems() {
        ensure!(report["original"]["redemption"]["maximum"] == report["cellscript"]["redemption"]["maximum"]);
    }
    ensure!(report["original"]["accumulated_rate"] == report["cellscript"]["accumulated_rate"]);
    ensure!(report["original"]["deposit"]["header"]["number"] == report["cellscript"]["deposit"]["header"]["number"]);
    ensure!(
        report["original"]["mint"]["tx"]["outputs"][0]["type"]
            != report["cellscript"]["mint"]["tx"]["outputs"][0]["type"]
    );
    verify(report, false, trial)?;
    verify(report, true, trial)
}

#[test]
#[ignore = "requires the pinned node template and both Logic binaries"]
fn archived() -> Result<()> {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs");
    for trial in Trial::ALL {
        eprintln!("{}", trial.filename());
        let report: Value = serde_json::from_slice(&fs::read(docs.join(trial.filename()))?)?;
        check(&report, trial)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires the pinned node template and both Logic binaries"]
fn altered_evidence() -> Result<()> {
    let report: Value = serde_json::from_str(include_str!("../../docs/signed-logic.json"))?;
    let arm = &report["cellscript"];
    let mut changed = arm["deposit"].clone();
    changed["header"]["dao"] = arm["mint"]["header"]["dao"].clone();
    ensure!(conversion(&changed).is_err());
    let mut changed = arm["mint"].clone();
    changed["tx"]["witnesses"] = arm["transfer"]["tx"]["witnesses"].clone();
    let tx = unpack(&changed["tx"])?.into_view();
    ensure!(changed["tx_hash"] == hex0x(tx.hash().as_slice()));
    ensure!(block(&changed, &tx).is_err());
    ensure!(verify_signature(&changed, 0, &arm["deposit"], 1).is_err());
    let mut changed = report.clone();
    changed["cellscript"]["deposit"]["cycles"] = json!("0x1");
    ensure!(verify(&changed, true, Trial::Transfer).is_err());
    let mut changed = report.clone();
    changed["cellscript"]["rejected"][5]["tx"] = arm["mint"]["tx"].clone();
    ensure!(verify(&changed, true, Trial::Transfer).is_err());

    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs");
    for trial in Trial::ALL.into_iter().filter(|t| t.redeems()) {
        let report: Value = serde_json::from_slice(&fs::read(docs.join(trial.filename()))?)?;
        let mut changed = report.clone();
        changed["cellscript"]["redemption"]["first_mature_tip"] =
            report["cellscript"]["redemption"]["previous_tip"].clone();
        ensure!(verify(&changed, true, trial).is_err());
        let mut changed = report.clone();
        changed["cellscript"]["redemption"]["maximum"] = json!("0x1");
        ensure!(check(&changed, trial).is_err());
    }
    Ok(())
}

#[test]
#[ignore = "requires LOGIC_RECEIPT from --logic"]
fn fresh() -> Result<()> {
    let path = std::env::var("LOGIC_RECEIPT")?;
    let report: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let trial = Trial::ALL
        .into_iter()
        .chain([Trial::DualData2])
        .find(|trial| Path::new(&path).ends_with(trial.filename()))
        .context("unknown Logic receipt name")?;
    check(&report, trial)
}

fn verify_redemption(
    vm: &mut Vm,
    contracts: &Contracts,
    deposit: &Value,
    withdrawal: &Value,
    paid: &Value,
) -> Result<()> {
    let (mut expected, target) = maturity::build_redemption(contracts, deposit, withdrawal)?;
    let previous = maturity::header(&paid["previous_tip"])?;
    let first = maturity::header(&paid["first_mature_tip"])?;
    let prepared = maturity::header(&withdrawal["header"])?;
    ensure!(prepared.number() < previous.number());
    let mut prior = prepared.number();
    for row in paid["checkpoints"].as_array().context("checkpoint list")? {
        let n = u64::from_str_radix(row["number"].as_str().context("height")?.trim_start_matches("0x"), 16)?;
        ensure!(prior < n && n < first.number());
        prior = n;
    }
    ensure!(prior > prepared.number());
    ensure!(previous.epoch() < target && first.epoch() >= target);
    ensure!(previous.number() + 1 == first.number() && first.parent_hash() == previous.hash());
    ensure!(paid["maximum"] == expected["outputs"][0]["capacity"]);
    ensure!(paid["before_maturity_dry_run"]["cycles"] == paid["cycles"]);
    ensure!(paid["mature_acceptance"] == json!({"fee":"0x0","cycles":paid["cycles"]}));
    ensure!(paid["immature_rejection"].as_str().context("early pool result")?.contains("Immature(Inputs[0])"));
    let error =
        vm.verify_tx(&unpack(&expected)?.into_view(), LIMIT).err().context("unsigned redemption accepted")?.to_string();
    let control = &paid["unsigned_control"];
    ensure!(control["matched_expected"] == true && control["status"] == "rejected");
    for text in [&error, control["reason"].as_str().context("unsigned rejection")?] {
        ensure!(text.contains("Inputs[0].Lock") && text.contains(&SECP[2..]) && text.contains("error code -11 "));
    }
    expected["witnesses"][0] = paid["tx"]["witnesses"][0].clone();
    ensure!(expected == paid["tx"]);
    let tx = insert(vm, &expected, paid)?.into_view();
    let committed = block(paid, &tx)?;
    ensure!(committed.number() > first.number() && committed.epoch() >= target);
    crate::receipts::verify_group(paid, 0, withdrawal, 0, maturity::witness)?;
    replay_groups(vm, "redemption", paid, &tx)?;

    // The final DAO spend has one physical witness shared by secp and DAO.
    // Keep the original signature but change the referenced deposit header.
    let mut changed = paid.clone();
    let raw = decode_hex(changed["tx"]["witnesses"][0].as_str().context("redemption witness")?)?;
    let altered = packed::WitnessArgs::from_slice(&raw)?
        .as_builder()
        .input_type(Some(Bytes::copy_from_slice(&1u64.to_le_bytes())).pack())
        .build();
    changed["tx"]["witnesses"][0] = json!(hex0x(altered.as_slice()));
    let altered = unpack(&changed["tx"])?.into_view();
    ensure!(tx.hash() == altered.hash());
    ensure!(block(&changed, &altered).is_err());
    ensure!(crate::receipts::verify_group(&changed, 0, withdrawal, 0, maturity::witness).is_err());
    let error = vm.verify_tx(&altered, LIMIT).err().context("altered DAO index accepted")?.to_string();
    ensure!(error.contains("Inputs[0].Lock") && error.contains(&SECP[2..]));
    Ok(())
}
