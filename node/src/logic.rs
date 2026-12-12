// SPDX-License-Identifier: MIT
//! A deposit, receipt conversion and transfer on an isolated chain for each Logic.
use super::*;
use trade::code_dep;

#[path = "logic_maturity.rs"]
mod maturity;

const ORIGINALS: &str = "tests/benchmarks/ickb_diff/original_binaries";
const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";
const DAO_CODE: &str = "0x82d76d1b75fe2fd9a27dfbaa65a039221a380d76c926f378d3f81cf3e7e13f2e";
const DAO_HASH: &str = "0xcc77c4deac05d68ab5b26828f0bf4565a8d73113d7bb7e92b8362b8a74e58e58";
const XUDT_CODE: &str = "0x50bd8d6680b8b9cf98b73f3c08faf8b2a21914311954118ad6609be6e78a1b95";
const PRINCIPAL: u64 = 1_000 * SHANNONS;
// Capacity field, empty-args Logic Lock, DAO Type and DAO deposit data.
const DEPOSIT: u64 = PRINCIPAL + (8 + 33 + 33 + 8) * SHANNONS;
const RECEIPT: u64 = 200 * SHANNONS;

#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum Trial {
    Transfer,
    Withdrawal,
    WithdrawalData2,
    DualData2,
    Maturity,
    MaturityData2,
}

impl Trial {
    #[cfg(test)]
    const ALL: [Self; 5] = [Self::Transfer, Self::Withdrawal, Self::WithdrawalData2, Self::Maturity, Self::MaturityData2];

    fn redeems(self) -> bool {
        matches!(self, Self::Maturity | Self::MaturityData2)
    }

    fn filename(self) -> &'static str {
        match self {
            Self::Transfer => "signed-logic.json",
            Self::Withdrawal => "signed-withdrawal.json",
            Self::DualData2 => "signed-dual-data2.json",
            Self::WithdrawalData2 => "signed-withdrawal-data2.json",
            Self::Maturity => "signed-maturity.json",
            Self::MaturityData2 => "signed-maturity-data2.json",
        }
    }
}

fn binaries(root: &Path, translated: bool, trial: Trial) -> Result<[Vec<u8>; 2]> {
    let originals = root.join(ORIGINALS);
    let (path, digest) = if translated && trial == Trial::DualData2 {
        (root.join("target/dual-package/build/main.elf"), "0xa3378f25971e0010cdc3e0bd51a203d3461ec9841cf7a80e5bee5e9cbc160cc6")
    } else if translated {
        (root.join("target/artifacts/logic.elf"), "0x9d1ca6a9ff685c68c5be1a45254406d8e59bfba44554273c6219853e3712bf45")
    } else {
        (originals.join("ickb_logic"), "0x895fb68f8e549c45dbed5555d602396419428d67b394bd45b677c7b4d92cd9b7")
    };
    let logic = fs::read(path)?;
    let token = fs::read(originals.join("xudt"))?;
    ensure!(sha256_hex(&logic) == digest && ckb_hash_hex(&token) == XUDT_CODE);
    Ok([logic, token])
}

fn script_hash(script: &Value) -> Result<String> {
    let script: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(script.clone())?.into();
    Ok(hex0x(script.calc_script_hash().as_slice()))
}

fn conversion(deposit: &Value) -> Result<(u64, u128)> {
    let header = &deposit["header"];
    let view: ckb_types::core::HeaderView =
        serde_json::from_value::<ckb_jsonrpc_types::HeaderView>(header.clone())?.into();
    ensure!(header["hash"] == hex0x(view.hash().as_slice()) && header["hash"] == deposit["status"]["block_hash"]);
    let rate = u64::from_le_bytes(view.dao().as_slice()[8..16].try_into()?);
    // This single minimum-size deposit falls below the oversize fee threshold.
    ensure!(rate >= 10_000_000_000_000_000);
    let amount = u128::from(PRINCIPAL) * 10_000_000_000_000_000 / u128::from(rate);
    ensure!(amount > 0 && amount <= u128::from(PRINCIPAL));
    Ok((rate, amount))
}

struct Contracts {
    logic: Value,
    token: Value,
    secp_dep: Value,
    dao_dep: Value,
    logic_dep: Value,
    token_dep: Value,
}

impl Contracts {
    fn new(deploy: &Value, code: &[u8], cellbase: &str, dep_groups: &str, trial: Trial) -> Result<Self> {
        let kind = if matches!(trial, Trial::WithdrawalData2 | Trial::MaturityData2 | Trial::DualData2) { "data2" } else { "data1" };
        let logic = json!({"code_hash":ckb_hash_hex(code),"hash_type":kind,"args":"0x"});
        let args = format!("{}00000080", script_hash(&logic)?);
        let token = json!({"code_hash":XUDT_CODE,"hash_type":"data1","args":args});
        let secp_dep = json!({"dep_type":"dep_group","out_point":out_point(dep_groups,0)});
        let dao_dep = json!({"dep_type":"code","out_point":out_point(cellbase,2)});
        Ok(Self { logic, token, secp_dep, dao_dep, logic_dep: code_dep(deploy, 0)?, token_dep: code_dep(deploy, 1)? })
    }

    fn deposit(&self, deploy: &Value, quantity: u32) -> Result<Value> {
        let mut dao = output(DEPOSIT, &self.logic);
        dao["type"] = json!({"code_hash":DAO_CODE, "hash_type":"type","args":"0x"});
        ensure!(script_hash(&dao["type"])? == DAO_HASH);
        let mut receipt = output(RECEIPT, &deploy["tx"]["outputs"][2]["lock"]);
        receipt["type"] = self.logic.clone();
        let mut data = quantity.to_le_bytes().to_vec();
        data.extend(PRINCIPAL.to_le_bytes());
        transaction(
            &[input(deploy, 2)],
            vec![dao, receipt],
            vec![hex0x(&[0; 8]), hex0x(&data)],
            vec![self.secp_dep.clone(), self.dao_dep.clone(), self.logic_dep.clone()],
            vec!["0x".into()],
            vec![],
        )
    }

    fn mint(&self, deposit: &Value, amount: u128) -> Result<Value> {
        let mut cell = output(RECEIPT, &deposit["tx"]["outputs"][1]["lock"]);
        cell["type"] = self.token.clone();
        let header = deposit["status"]["block_hash"].as_str().context("deposit header")?.to_owned();
        transaction(
            &[input(deposit, 1)],
            vec![cell],
            vec![hex0x(&amount.to_le_bytes())],
            vec![self.secp_dep.clone(), self.logic_dep.clone(), self.token_dep.clone()],
            vec!["0x".into()],
            vec![header],
        )
    }

    fn transfer(&self, mint: &Value, recipient: &Value, amount: u128) -> Result<Value> {
        let mut cell = output(RECEIPT, recipient);
        cell["type"] = self.token.clone();
        transaction(
            &[input(mint, 0)],
            vec![cell],
            vec![hex0x(&amount.to_le_bytes())],
            vec![self.secp_dep.clone(), self.token_dep.clone()],
            vec!["0x".into()],
            vec![],
        )
    }
}

fn run(net: &mut CkbDevnet, genesis: &Value, translated: bool, trial: Trial) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let cellbase = base["hash"].as_str().context("genesis cellbase")?;
    let groups = genesis["transactions"][1]["hash"].as_str().context("genesis dep groups")?;
    ensure!(ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp code")?)?) == SECP);
    ensure!(script_hash(&base["outputs"][2]["type"])? == DAO_CODE);
    let dao = fs::read(Path::new(ORIGINALS).join("dao"))?;
    ensure!(base["outputs_data"][2] == hex0x(&dao), "genesis DAO bytes differ from reference");
    let code = binaries(Path::new("."), translated, trial)?;
    let (key, wallet) = user(&json!(SECP))?;
    let (holder, recipient) = user(&json!(SECP))?;
    ensure!(recipient != wallet);
    let cap = code.each_ref().map(|b| (b.len() as u64 + 100) * SHANNONS);
    let required = cap.iter().sum::<u64>() + DEPOSIT + RECEIPT;
    // Mine the same initial funding on each chain to align deposit heights.
    let funding = net.collect_spendable(90_000 * SHANNONS)?;
    ensure!(required + 100 * SHANNONS <= 90_000 * SHANNONS);
    let change = funding["total_capacity"].as_u64().context("funding")? - required;
    let mut outputs = cap.into_iter().map(|c| output(c, &always_success_lock("0x"))).collect::<Vec<_>>();
    outputs.extend([output(DEPOSIT + RECEIPT, &wallet), output(change, &wallet)]);
    let mut setup = build(funding_cells(&funding), outputs, vec![always_success_dep(cellbase)])?;
    for (i, elf) in code.iter().enumerate() {
        setup["outputs_data"][i] = json!(hex0x(elf));
    }
    let mut deploy = record(net, &setup, "deploy Logic and original xUDT")?;
    let contracts = Contracts::new(&deploy, &code[0], cellbase, groups, trial)?;
    let logic_hash = ckb_hash_hex(&code[0]);
    let mut rejected = Vec::new();
    let mut reject = |tx: &Value, label: &str, source: &str, hash: &str, exit: i64| -> Result<()> {
        let mut record = net.dry_run_rejects(tx, label, Some(source), Some(hash), Some(exit))?;
        record["tx"] = tx.clone();
        rejected.push(record);
        Ok(())
    };
    let mut deposit = contracts.deposit(&deploy, 1)?;
    reject(&deposit, "unsigned deposit", "Inputs[0].Lock", SECP, -2)?;
    let mut mismatch = contracts.deposit(&deploy, 2)?;
    sign(&mut mismatch, 0, &key)?;
    reject(&mismatch, "two receipt units for one deposit", "Outputs[1].Type", &logic_hash, 10)?;
    sign(&mut deposit, 0, &key)?;
    let deposit = record(net, &deposit, "deposit and issue receipt")?;
    let (rate, amount) = conversion(&deposit)?;
    let mut mint = contracts.mint(&deposit, amount)?;
    reject(&mint, "unsigned conversion", "Inputs[0].Lock", SECP, -2)?;
    let mut missing = mint.clone();
    missing["header_deps"] = json!([]);
    sign(&mut missing, 0, &key)?;
    reject(&missing, "missing deposit header", "Inputs[0].Type", &logic_hash, if translated { 46 } else { 2 })?;
    let mut extra = contracts.mint(&deposit, amount + 1)?;
    sign(&mut extra, 0, &key)?;
    reject(&extra, "overmint one unit", "Inputs[0].Type", &logic_hash, 11)?;
    let mut cross = mint.clone();
    let other = binaries(Path::new("."), !translated, trial)?;
    cross["outputs"][0]["type"] = Contracts::new(&deploy, &other[0], cellbase, groups, trial)?.token;
    sign(&mut cross, 0, &key)?;
    // Both Types fail. The pinned node visits Type groups in Script hash order.
    if script_hash(&contracts.logic)? < script_hash(&cross["outputs"][0]["type"])? {
        reject(&cross, "mint under the other Logic identity", "Inputs[0].Type", &logic_hash, 11)?;
    } else {
        reject(&cross, "mint under the other Logic identity", "Outputs[0].Type", XUDT_CODE, -52)?;
    }
    sign(&mut mint, 0, &key)?;
    let mint = record(net, &mint, "convert receipt into xUDT")?;
    let mut transfer = contracts.transfer(&mint, &recipient, amount)?;
    reject(&transfer, "unsigned token spend", "Inputs[0].Lock", SECP, -2)?;
    let mut extra = contracts.transfer(&mint, &recipient, amount + 1)?;
    sign(&mut extra, 0, &key)?;
    reject(&extra, "create one unit on transfer", "Inputs[0].Type", XUDT_CODE, -52)?;
    sign(&mut transfer, 0, &key)?;
    let transfer = record(net, &transfer, "transfer converted tokens")?;
    net.wait_live_cell(committed_transaction_hash(&deposit)?, 0)?;

    let withdrawal = if trial != Trial::Transfer {
        let mut request = contracts.withdraw(&deposit, &transfer)?;
        reject(&request, "unsigned token holder", "Inputs[1].Lock", SECP, -2)?;
        let mut short = request.clone();
        short["outputs"][1]["type"] = contracts.token.clone();
        short["outputs_data"][1] = json!(hex0x(&1u128.to_le_bytes()));
        sign(&mut short, 1, &holder)?;
        reject(&short, "burn one unit too few", "Inputs[0].Lock", &logic_hash, 11)?;
        let mut missing = request.clone();
        missing["header_deps"] = json!([]);
        sign(&mut missing, 1, &holder)?;
        reject(
            &missing,
            "withdraw without the deposit header",
            "Inputs[0].Lock",
            &logic_hash,
            if translated { 46 } else { 2 },
        )?;
        let mut wrong_lock = request.clone();
        wrong_lock["outputs"][0]["lock"] = contracts.logic.clone();
        sign(&mut wrong_lock, 1, &holder)?;
        reject(&wrong_lock, "keep Logic as request lock", "Inputs[0].Lock", &logic_hash, 6)?;
        sign(&mut request, 1, &holder)?;
        Some(record(net, &request, "consume the deposit and burn all tokens for a DAO withdrawal request")?)
    } else {
        None
    };
    deploy["tx"]["outputs_data"][0] = Value::Null;
    deploy["tx"]["outputs_data"][1] = Value::Null;
    let mut report = json!({"genesis_cellbase":cellbase,"genesis_dep_groups":groups,"dao_sha256":sha256_hex(&dao),
        "code_sha256":code.each_ref().map(|elf|sha256_hex(elf)), "deployment":deploy, "deposit":deposit,
        "accumulated_rate":rate.to_string(),"units":amount.to_string(),"mint":mint,"transfer":transfer,"rejected":rejected});
    if let Some(request) = withdrawal {
        if trial.redeems() {
            report["redemption"] = maturity::redeem(net, &contracts, &deposit, &request, &holder)?;
        }
        report["withdrawal"] = request;
    }
    Ok(report)
}

pub(super) fn replay(repo: &Path, binary: &Path, dir: &Path, version: &str, trial: Trial) -> Result<()> {
    let mut report = json!({"ckb":version,"revision":include_str!("../ckb.rev").trim(),"binary_sha256":sha256_hex(&fs::read(binary)?)});
    let run_chain = |name: &str, translated: bool| -> Result<(Value, Value)> {
        let mut net = CkbDevnet::new(repo.to_path_buf(), binary.to_path_buf(), dir.join(name))?;
        net.start()?;
        let genesis = net.get_block_by_number(0)?;
        let info = net.rpc("get_blockchain_info", vec![])?;
        ensure!(info["chain"] == "ckb_integration_test");
        let network = json!({"chain_id":info["chain"],"genesis_hash":genesis["header"]["hash"]});
        Ok((network, run(&mut net, &genesis, translated, trial)?))
    };
    let ((network, original), (other, cellscript)) = if trial.redeems() {
        thread::scope(|s| -> Result<_> {
            let first = s.spawn(|| run_chain("original", false));
            let second = run_chain("cellscript", true);
            Ok((first.join().map_err(|_| anyhow::anyhow!("original chain run panicked"))??, second?))
        })?
    } else {
        (run_chain("original", false)?, run_chain("cellscript", true)?)
    };
    ensure!(network == other);
    report["network"] = network;
    report["original"] = original;
    report["cellscript"] = cellscript;
    ensure!(
        report["original"]["accumulated_rate"] == report["cellscript"]["accumulated_rate"],
        "deposit rates differed"
    );
    ensure!(report["original"]["deposit"]["header"]["number"] == report["cellscript"]["deposit"]["header"]["number"]);
    fs::write(dir.join(trial.filename()), serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

// Retain the other transaction in each two-transaction block so the offline
// verifier can recompute its transactions root without publishing either ELF.
fn record(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let mut receipt = commit(net, tx, label)?;
    let block = net.get_block(receipt["status"]["block_hash"].as_str().context("block hash")?)?;
    let txs = block["transactions"].as_array().context("block transactions")?;
    ensure!(txs.len() == 2 && txs[1]["hash"] == receipt["tx_hash"]);
    receipt["header"] = block["header"].clone();
    receipt["cellbase"] = txs[0].clone();
    Ok(receipt)
}

#[cfg(test)]
#[path = "logic_receipts.rs"]
mod verification;

impl Contracts {
    fn withdraw(&self, deposit: &Value, transfer: &Value) -> Result<Value> {
        let holder = &transfer["tx"]["outputs"][0]["lock"];
        let mut request = deposit["tx"]["outputs"][0].clone();
        request["lock"] = holder.clone();
        let header = &deposit["header"];
        let number =
            u64::from_str_radix(header["number"].as_str().context("deposit height")?.trim_start_matches("0x"), 16)?;
        transaction(
            &[input(deposit, 0), input(transfer, 0)],
            vec![request, output(RECEIPT, holder)],
            vec![hex0x(&number.to_le_bytes()), "0x".into()],
            vec![self.secp_dep.clone(), self.dao_dep.clone(), self.logic_dep.clone(), self.token_dep.clone()],
            vec!["0x".into(), "0x".into()],
            vec![header["hash"].as_str().context("deposit header")?.to_owned()],
        )
    }
}
