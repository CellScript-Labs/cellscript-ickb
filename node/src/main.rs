//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{bytes::Bytes, packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

fn user(secp_hash: &Value) -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":secp_hash,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

fn witness(signature: &[u8]) -> Vec<u8> {
    packed::WitnessArgs::new_builder().lock(Some(Bytes::copy_from_slice(signature)).pack()).build().as_slice().to_vec()
}

// Each signed transaction has one secp input in its group and no extra witnesses.
fn sign(tx: &mut Value, index: usize, key: &SecretKey) -> Result<()> {
    sign_group(tx, index, key, witness)
}

fn sign_group(tx: &mut Value, index: usize, key: &SecretKey, encode: fn(&[u8]) -> Vec<u8>) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    ensure!(rpc.inputs.len() == rpc.witnesses.len() && index < rpc.inputs.len());
    let packed: packed::Transaction = rpc.into();
    let empty = encode(&[0; 65]);
    let mut preimage = packed.calc_tx_hash().as_slice().to_vec();
    preimage.extend((empty.len() as u64).to_le_bytes());
    preimage.extend(empty);
    let message = Message::from_digest(ckb_hash(&preimage));
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
    let mut sig = bytes.to_vec();
    sig.push(i32::from(id) as u8);
    tx["witnesses"][index] = json!(hex0x(&encode(&sig)));
    Ok(())
}

fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn build(inputs: &[Value], outputs: Vec<Value>, deps: Vec<Value>) -> Result<Value> {
    let data = vec!["0x".into(); outputs.len()];
    transaction(inputs, outputs, data, deps, vec!["0x".into(); inputs.len()], vec![])
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            ensure!(status["transaction"]["witnesses"] == tx["witnesses"], "committed witnesses differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

mod logic;
mod trade;
use trade::{CAP, FILL, Trade, admit, programs};

fn run(net: &mut CkbDevnet, genesis: &Value, network: &Value, translated: bool, dir: &Path) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let always = always_success_dep(base["hash"].as_str().context("genesis cellbase")?);
    let secp = ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp code")?)?);
    let secp_dep = json!({"out_point":out_point(genesis["transactions"][1]["hash"].as_str().context("dep groups")?,0),"dep_type":"dep_group"});
    let (issuer_key, issuer) = user(&json!(&secp))?;
    let (bidder_key, bidder) = user(&json!(&secp))?;
    let code = programs(Path::new("."), translated)?;
    let code_cap = code.each_ref().map(|b| (b.len() as u64 + 100) * SHANNONS);
    let required = code_cap.iter().sum::<u64>() + 2 * CAP;
    let funding = net.collect_spendable(required + CAP)?;
    let change = funding["total_capacity"].as_u64().context("total")? - required;
    let mut outputs = code_cap.into_iter().map(|c| output(c, &always_success_lock("0x"))).collect::<Vec<_>>();
    outputs.extend([output(CAP, &issuer), output(CAP, &bidder), output(change, &issuer)]);
    let mut setup = build(funding_cells(&funding), outputs, vec![always])?;
    for (i, elf) in code.iter().enumerate() {
        setup["outputs_data"][i] = json!(hex0x(elf));
    }
    let mut deploy = commit(net, &setup, "deploy two Locks and xUDT")?;
    let trade = Trade::new(&deploy, &code)?;
    let mut post = trade.post(&deploy, &secp_dep)?;
    sign(&mut post, 0, &issuer_key)?;
    let missing_bidder = net.dry_run_rejects(&post, "unsigned bidder", Some("Inputs[1].Lock"), Some(&secp), Some(-2))?;
    sign(&mut post, 1, &bidder_key)?;
    let mut unsigned = post.clone();
    unsigned["witnesses"][0] = json!("0x");
    let missing_issuer = net.dry_run_rejects(&unsigned, "unsigned issuer", Some("Inputs[0].Lock"), Some(&secp), Some(-2))?;
    let posted = commit(net, &post, "two parties post signed orders")?;
    let fill = trade.settlement(&posted, FILL, FILL, FILL)?;
    let admission =
        if translated { admit(Path::new("target/settlement"), network, &posted, &fill, Some(dir))? } else { Value::Null };
    let mut rejected = vec![missing_issuer, missing_bidder];
    for (name, price, remaining, paid, source, program, exit) in [
        ("one shannon short", FILL - 1, FILL, FILL, "Inputs[0].Lock", 0, if translated { 49 } else { 18 }),
        ("one token unit short", FILL, FILL + 1, FILL - 1, "Inputs[1].Lock", 1, if translated { 5 } else { 12 }),
        ("extra token unit", FILL, FILL, FILL + 1, "Inputs[0].Type", 2, -52),
    ] {
        let invalid = trade.settlement(&posted, price, remaining, paid)?;
        rejected.push(net.dry_run_rejects(&invalid, name, Some(source), Some(&ckb_hash_hex(&code[program])), Some(exit))?);
    }
    let filled = commit(net, &fill, "settle both orders")?;
    if translated {
        ensure!(admission["tx_hash"] == filled["tx_hash"]);
    }
    // Spend the paid tokens under the bidder's real Lock without consuming an issuer input.
    let (_, receiver) = user(&json!(&secp))?;
    ensure!(receiver != issuer && receiver != bidder);
    let mut payout = trade.payout(&filled, &receiver, &secp_dep)?;
    rejected.push(net.dry_run_rejects(&payout, "unsigned token spend", Some("Inputs[0].Lock"), Some(&secp), Some(-2))?);
    sign(&mut payout, 0, &bidder_key)?;
    let paid = commit(net, &payout, "bidder transfers the received tokens")?;
    net.wait_live_cell(committed_transaction_hash(&deploy)?, 5)?;
    net.wait_live_cell(committed_transaction_hash(&filled)?, 0)?;
    for i in 0..3 {
        deploy["tx"]["outputs_data"][i] = Value::Null;
    }
    Ok(json!({"deployment":deploy,"posted":posted,"filled":filled,"paid":paid,"rejected":rejected,"admission":admission,
        "code_sha256":code.each_ref().map(|elf|sha256_hex(elf))}))
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = Command::new(&binary).arg("--version").output()?;
    let version = String::from_utf8(version.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "unexpected CKB version {version}");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let trial = match std::env::args().nth(1).as_deref() {
        Some("--logic") => Some(logic::Trial::Transfer),
        Some("--logic-withdrawal") => Some(logic::Trial::Withdrawal),
        Some("--logic-dual-data2") => Some(logic::Trial::DualData2),
        Some("--logic-withdrawal-data2") => Some(logic::Trial::WithdrawalData2),
        Some("--logic-maturity") => Some(logic::Trial::Maturity),
        Some("--logic-maturity-data2") => Some(logic::Trial::MaturityData2),
        Some(arg) => bail!("unknown trial {arg}"),
        None => None,
    };
    if let Some(trial) = trial {
        return logic::replay(&repo, &binary, &dir, version.trim(), trial);
    }
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let info = net.rpc("get_blockchain_info", vec![])?;
    ensure!(info["chain"] == "ckb_integration_test");
    let network = json!({"chain_id":info["chain"],"genesis_hash":genesis["header"]["hash"]});
    let reference = run(&mut net, &genesis, &network, false, &dir)?;
    let translated = run(&mut net, &genesis, &network, true, &dir)?;
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),
        "network":network,"original":reference,"cellscript":translated});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

#[cfg(test)]
mod costs;
#[cfg(test)]
mod receipts;
