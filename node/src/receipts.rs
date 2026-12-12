use super::*;
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};

pub(super) fn verify_signature(receipt: &Value, index: usize, source: &Value, output: usize) -> Result<()> {
    verify_group(receipt, index, source, output, witness)
}

pub(super) fn verify_group(
    receipt: &Value,
    index: usize,
    source: &Value,
    output: usize,
    encode: fn(&[u8]) -> Vec<u8>,
) -> Result<()> {
    let tx = &receipt["tx"];
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(tx["inputs"][index]["previous_output"] == out_point(committed_transaction_hash(source)?, output as u64));
    ensure!(packed.raw().inputs().len() == packed.witnesses().len());
    let witness_args = packed::WitnessArgs::from_slice(&packed.witnesses().get(index).context("witness")?.raw_data())?;
    let bytes = witness_args.lock().to_opt().context("signature missing")?.raw_data();
    ensure!(bytes.len() == 65 && witness_args.as_slice() == encode(&bytes));
    let sig = RecoverableSignature::from_compact(&bytes[..64], RecoveryId::try_from(i32::from(bytes[64]))?)?;
    let placeholder = encode(&[0; 65]);
    let mut data = packed.calc_tx_hash().as_slice().to_vec();
    data.extend((placeholder.len() as u64).to_le_bytes());
    data.extend(placeholder);
    let digest = Message::from_digest(ckb_hash(&data));
    let public = Secp256k1::new().recover_ecdsa(&digest, &sig)?;
    let lock = &source["tx"]["outputs"][output]["lock"];
    ensure!(lock["hash_type"] == "data");
    ensure!(lock["args"] == hex0x(&ckb_hash(&public.serialize())[..20]));
    ensure!(lock["code_hash"] == "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649");
    Ok(())
}

const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";

fn verify(run: &Value, network: &Value, translated: bool) -> Result<[u64; 3]> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let code = programs(root, translated)?;
    let deploy = &run["deployment"];
    let posted = &run["posted"];
    let filled = &run["filled"];
    let paid = &run["paid"];
    for step in ["deployment", "posted", "filled", "paid"] {
        let mut tx = run[step]["tx"].clone();
        if step == "deployment" {
            ensure!(tx["outputs_data"].as_array().context("deployment data")?.len() == 6);
            for (i, elf) in code.iter().enumerate() {
                ensure!(run["code_sha256"][i] == sha256_hex(elf));
                ensure!(tx["outputs_data"][i].is_null());
                tx["outputs_data"][i] = json!(hex0x(elf));
                ensure!(tx["outputs"][i] == output((elf.len() as u64 + 100) * SHANNONS, &always_success_lock("0x")));
            }
            for i in [3, 4] {
                ensure!(tx["outputs"][i] == output(CAP, &tx["outputs"][i]["lock"]));
            }
            ensure!(tx["outputs"][5]["lock"] == tx["outputs"][3]["lock"]);
        }
        let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx)?;
        let packed: packed::Transaction = rpc.into();
        ensure!(run[step]["tx_hash"] == hex0x(packed.calc_tx_hash().as_slice()));
        ensure!(run[step]["status"]["status"] == "committed");
        ensure!(run[step]["status"]["block_hash"].is_string());
    }
    let secp_dep = json!({"dep_type":"dep_group","out_point":out_point("0x9343826020c05fa36ed85c9d1c7d160f961f72368476ae040772bf8a4cb9d3ac",0)});
    let trade = Trade::new(deploy, &code)?;
    let mut post = trade.post(deploy, &secp_dep)?;
    post["witnesses"] = posted["tx"]["witnesses"].clone();
    ensure!(post == posted["tx"]);
    verify_signature(posted, 0, deploy, 3)?;
    verify_signature(posted, 1, deploy, 4)?;
    let fill = trade.settlement(posted, FILL, FILL, FILL)?;
    ensure!(filled["tx"] == fill);
    if translated {
        let receipt = admit(&root.join("target/settlement"), network, posted, &fill, None)?;
        ensure!(receipt == run["admission"] && receipt["tx_hash"] == filled["tx_hash"]);
        ensure!(receipt["bytes"] == 788 && receipt["structural_verification"] == "verified");
    } else {
        ensure!(run["admission"].is_null());
    }
    let receiver = &paid["tx"]["outputs"][0]["lock"];
    ensure!(receiver["code_hash"] == SECP && receiver["hash_type"] == "data");
    ensure!(receiver != &deploy["tx"]["outputs"][3]["lock"] && receiver != &deploy["tx"]["outputs"][4]["lock"]);
    let mut payment = trade.payout(filled, receiver, &secp_dep)?;
    payment["witnesses"] = paid["tx"]["witnesses"].clone();
    ensure!(payment == paid["tx"]);
    verify_signature(paid, 0, filled, 1)?;

    let measured = costs::settlement(run, &code)?;
    let checks = [
        ("Inputs[0].Lock", SECP.to_owned(), -2),
        ("Inputs[1].Lock", SECP.to_owned(), -2),
        ("Inputs[0].Lock", ckb_hash_hex(&code[0]), if translated { 49 } else { 18 }),
        ("Inputs[1].Lock", ckb_hash_hex(&code[1]), if translated { 5 } else { 12 }),
        ("Inputs[0].Type", ckb_hash_hex(&code[2]), -52),
        ("Inputs[0].Lock", SECP.to_owned(), -2),
    ];
    ensure!(run["rejected"].as_array().context("controls")?.len() == checks.len());
    for (i, (source, hash, exit)) in checks.iter().enumerate() {
        let item = &run["rejected"][i];
        ensure!(item["matched_expected"] == true && item["status"] == "rejected");
        ensure!(item["expected"] == json!({"source":source,"data_hash":hash,"error_code":exit}));
        let reason = item["reason"].as_str().context("rejection message")?;
        ensure!(reason.contains(source) && reason.contains(&hash[2..]) && reason.contains(&format!("error code {exit} ")));
    }
    Ok(measured)
}

fn evidence() -> Result<Value> {
    let evidence: Value = serde_json::from_str(include_str!("../../docs/signed.json"))?;
    ensure!(evidence["revision"] == include_str!("../ckb.rev").trim());
    ensure!(
        evidence["network"]
            == json!({"chain_id":"ckb_integration_test",
        "genesis_hash":"0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5"})
    );
    Ok(evidence)
}

#[test]
fn verify_posting_settlement_and_token_spend() -> Result<()> {
    let saved = evidence()?;
    verify(&saved["original"], &saved["network"], false)?;
    let translated = &saved["cellscript"];
    verify(translated, &saved["network"], true)?;
    // Reconstruct the deployment-bound input and bytes from verified receipts.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let replay = root.join("target/receipt-replay");
    fs::create_dir_all(&replay)?;
    let result = admit(
        &root.join("target/settlement"),
        &saved["network"],
        &translated["posted"],
        &translated["filled"]["tx"],
        Some(&replay),
    )?;
    ensure!(result == translated["admission"]);
    Ok(())
}

#[test]
fn reject_swapped_witnesses_and_modified_admission() -> Result<()> {
    let saved = evidence()?;
    let mut changed = saved["cellscript"].clone();
    changed["posted"]["tx"]["witnesses"].as_array_mut().unwrap().swap(0, 1);
    // Witness changes preserve the raw transaction hash. Public key recovery must still fail.
    ensure!(verify_signature(&changed["posted"], 0, &changed["deployment"], 3).is_err());
    ensure!(verify(&changed, &saved["network"], true).is_err());
    let mut changed = saved["original"].clone();
    changed["filled"]["cycles"] = json!("0x1");
    ensure!(verify(&changed, &saved["network"], false).is_err());
    let mut changed = saved["cellscript"].clone();
    changed["admission"]["fee"] = json!(1);
    ensure!(verify(&changed, &saved["network"], true).is_err());
    Ok(())
}

#[test]
#[ignore = "requires a separately generated transaction receipt"]
fn independent_chain() -> Result<()> {
    let path = std::env::var("SETTLEMENT_RECEIPT")?;
    let report: Value = serde_json::from_slice(&fs::read(&path)?)?;
    ensure!(report["revision"] == include_str!("../ckb.rev").trim());
    ensure!(report["network"] == evidence()?["network"]);
    for (arm, translated) in [("original", false), ("cellscript", true)] {
        verify(&report[arm], &report["network"], translated)?;
    }
    Ok(())
}

#[test]
#[ignore = "public compiler only, requires the two archived deployments"]
fn archived_group_costs() -> Result<()> {
    let baseline = evidence()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let variant: Value = serde_json::from_slice(&fs::read(root.join("docs/settlement-variant.json"))?)?;
    for key in ["revision", "network", "binary_sha256"] {
        ensure!(variant[key] == baseline[key]);
    }
    for (arm, translated, first, second) in [
        ("original", false, [65843, 44039, 18699], [65843, 44039, 18714]),
        ("cellscript", true, [39044, 44035, 18699], [39044, 44035, 18699]),
    ] {
        let a = &baseline[arm];
        let b = &variant[arm];
        ensure!(a["code_sha256"] == b["code_sha256"]);
        ensure!(a["filled"]["tx_hash"] != b["filled"]["tx_hash"]);
        ensure!(a["filled"]["tx"]["witnesses"] == b["filled"]["tx"]["witnesses"]);
        ensure!(verify(a, &baseline["network"], translated)? == first);
        ensure!(verify(b, &variant["network"], translated)? == second);
    }
    // A cost copied from another committed transaction is still the wrong cost.
    let mut changed = variant["original"].clone();
    changed["filled"]["cycles"] = baseline["original"]["filled"]["cycles"].clone();
    ensure!(verify(&changed, &variant["network"], false).is_err());
    Ok(())
}
