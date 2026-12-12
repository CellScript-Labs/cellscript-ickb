//! Same price and quantities as the VM fixture, with actual funding and dependency outpoints.
use super::*;
use cellscript::protocol_bundle::{ProtocolBundleInput, check_protocol_bundle};
use cellscript_ckb_adapter::materialize_protocol_bundle_report;

pub const CAP: u64 = 1_000 * SHANNONS;
pub const FILL: u64 = 100 * SHANNONS;

pub fn programs(root: &Path, translated: bool) -> Result<[Vec<u8>; 3]> {
    let paths = if translated {
        ["target/settlement/limit.elf", "target/settlement/order.elf"]
    } else {
        ["tests/benchmarks/ickb_diff/original_binaries/limit_order", ".deps/nervina/target/dex-lock"]
    };
    let bytes = [
        fs::read(root.join(paths[0]))?,
        fs::read(root.join(paths[1]))?,
        fs::read(root.join("tests/benchmarks/ickb_diff/original_binaries/xudt"))?,
    ];
    let matrix: Value = serde_json::from_str(include_str!("../../docs/replacements.json"))?;
    let row = if translated { 3 } else { 0 };
    for (i, code) in bytes.iter().enumerate() {
        ensure!(matrix[row]["cases"][0]["groups"][i]["sha256"] == sha256_hex(code)[2..], "unexpected ELF {i}");
    }
    Ok(bytes)
}

fn packed_script(script: &Value) -> Result<packed::Script> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Script>(script.clone())?.into())
}

pub fn code_dep(deploy: &Value, index: u64) -> Result<Value> {
    Ok(json!({"out_point":out_point(committed_transaction_hash(deploy)?,index),"dep_type":"code"}))
}

pub struct Trade {
    pub limit: Value,
    pub dex: Value,
    pub token: Value,
    recipient: Value,
    master: packed::OutPoint,
    deps: Vec<Value>,
}

impl Trade {
    pub fn new(deploy: &Value, programs: &[Vec<u8>; 3]) -> Result<Self> {
        let output = &deploy["tx"]["outputs"];
        let issuer = &output[3]["lock"];
        let recipient = output[4]["lock"].clone();
        ensure!(*issuer != recipient);
        let script =
            |i: usize, args: &[u8]| json!({"code_hash":ckb_hash_hex(&programs[i]),"hash_type":"data2","args":hex0x(args)});
        let token = script(2, packed_script(issuer)?.calc_script_hash().as_slice());
        let mut args = packed_script(&recipient)?.as_slice().to_vec();
        args.push(2);
        args.extend((FILL as u128).to_be_bytes());
        args.extend(packed_script(&token)?.calc_script_hash().as_slice());
        // A live marker for the absolute reference, without a master Type or a mint claim.
        let master: ckb_jsonrpc_types::OutPoint = serde_json::from_value(out_point(committed_transaction_hash(deploy)?, 5))?;
        let deps = (0..3).map(|i| code_dep(deploy, i)).collect::<Result<_>>()?;
        Ok(Self { limit: script(0, &[]), dex: script(1, &args), token, recipient, master: master.into(), deps })
    }

    fn order_data(&self, amount: u64) -> String {
        let mut data = (amount as u128).to_le_bytes().to_vec();
        data.extend(1u32.to_le_bytes());
        data.extend(self.master.as_slice());
        for multiplier in [0u64, 0, 1, 1] {
            data.extend(multiplier.to_le_bytes());
        }
        data.push(6);
        hex0x(&data)
    }

    pub fn post(&self, deploy: &Value, secp_dep: &Value) -> Result<Value> {
        let mut ask = output(CAP, &self.limit);
        ask["type"] = self.token.clone();
        transaction(
            &[input(deploy, 3), input(deploy, 4)],
            vec![ask, output(CAP, &self.dex)],
            vec![self.order_data(FILL * 2), "0x".into()],
            vec![secp_dep.clone(), self.deps[2].clone()],
            vec!["0x".into(); 2],
            vec![],
        )
    }

    pub fn payout(&self, filled: &Value, receiver: &Value, secp_dep: &Value) -> Result<Value> {
        let mut cell = output(CAP - FILL, receiver);
        cell["type"] = self.token.clone();
        transaction(
            &[input(filled, 1)],
            vec![cell],
            vec![hex0x(&(FILL as u128).to_le_bytes())],
            vec![secp_dep.clone(), self.deps[2].clone()],
            vec!["0x".into()],
            vec![],
        )
    }

    pub fn settlement(&self, posted: &Value, price: u64, remaining: u64, paid: u64) -> Result<Value> {
        let mut limit = output(CAP + price, &self.limit);
        let mut payment = output(CAP - price, &self.recipient);
        limit["type"] = self.token.clone();
        payment["type"] = self.token.clone();
        transaction(
            &[input(posted, 0), input(posted, 1)],
            vec![limit, payment],
            vec![self.order_data(remaining), hex0x(&(paid as u128).to_le_bytes())],
            self.deps.clone(),
            vec![hex0x(packed::WitnessArgs::default().as_slice()); 2],
            vec![],
        )
    }
}

// Admit the actual live cell identities and require exact agreement with the independent builder.
pub fn admit(root: &Path, network: &Value, posted: &Value, fill: &Value, save: Option<&Path>) -> Result<Value> {
    let mut bundle: Value = serde_json::from_slice(&fs::read(root.join("input.json"))?)?;
    bundle["network"] = network.clone();
    for i in 0..3 {
        let mut dep = fill["cell_deps"][i].clone();
        dep["out_point"]["index"] = json!(i);
        bundle["transaction"]["cell_deps"][i] = dep.clone();
        if i < 2 {
            let deployment = &mut bundle["artifacts"][i]["deployment"];
            deployment["network"] = network.clone();
            deployment["script"] = posted["tx"]["outputs"][i]["lock"].clone();
            deployment["code_cell_dep"] = dep;
        }
    }
    for (offset, location, source) in [(0, "inputs", &posted["tx"]), (2, "outputs", fill)] {
        for i in 0..2 {
            let cell = &source["outputs"][i];
            let data = &source["outputs_data"][i];
            let commitment = ckb_hash_hex(&decode_hex(data.as_str().context("cell data")?)?);
            let slot = &mut bundle["transaction"][location][i];
            ensure!(cell["capacity"] == format!("0x{:x}", slot["capacity"].as_u64().context("capacity")?));
            slot["lock"] = cell["lock"].clone();
            slot["type"] = cell["type"].clone();
            slot["data"] = data.clone();
            slot["cell_commitment"] = json!(commitment);
            if offset == 0 {
                slot["out_point"] = input(posted, i as u64);
            }
            let role = &mut bundle["roles"][offset + i];
            role["expected_lock"] = cell["lock"].clone();
            role["expected_type"] = cell["type"].clone();
            role["cell_commitment"] = json!(commitment);
        }
    }
    let input: ProtocolBundleInput = serde_json::from_value(bundle)?;
    let report = check_protocol_bundle(&input, root)?;
    ensure!(report.status == "ok", "bundle conflicts {:?}", report.conflicts);
    let bytes = serde_json::to_vec_pretty(&report)?;
    let (tx, receipt) = materialize_protocol_bundle_report(&bytes)?;
    ensure!(receipt.fee_shannons == 0 && receipt.bundle_hash == report.bundle_hash);
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(fill.clone())?;
    let expected: packed::Transaction = rpc.into();
    ensure!(tx.data().as_slice() == expected.as_slice(), "materializer disagrees with signed orders");
    if let Some(dir) = save {
        fs::write(dir.join("bundle-input.json"), serde_json::to_vec_pretty(&input)?)?;
        fs::write(dir.join("bundle-report.json"), bytes)?;
        fs::write(dir.join("settlement.mol"), expected.as_slice())?;
    }
    Ok(json!({"tx_hash":receipt.raw_transaction_hash,"bytes":expected.as_slice().len(),"sha256":sha256_hex(expected.as_slice()),
        "fee":receipt.fee_shannons,"structural_verification":report.evidence.structural_verification}))
}
