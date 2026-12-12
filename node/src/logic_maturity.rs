// SPDX-License-Identifier: MIT
//! Advance the integration chain through the full DAO lock period.
use super::*;
use ckb_types::core::{Capacity, EpochNumberWithFraction, HeaderView};

pub(super) fn header(raw: &Value) -> Result<HeaderView> {
    let view: HeaderView = serde_json::from_value::<ckb_jsonrpc_types::HeaderView>(raw.clone())?.into();
    ensure!(raw["hash"] == hex0x(view.hash().as_slice()));
    Ok(view)
}

pub(super) fn witness(sig: &[u8]) -> Vec<u8> {
    // input_type is the little-endian index of the deposit header. Keep it
    // while replacing only the secp lock field with the signing placeholder.
    packed::WitnessArgs::new_builder()
        .lock(Some(Bytes::copy_from_slice(sig)).pack())
        .input_type(Some(Bytes::copy_from_slice(&0u64.to_le_bytes())).pack())
        .build()
        .as_slice()
        .to_vec()
}

fn rate(h: &HeaderView) -> Result<u64> {
    let r = u64::from_le_bytes(h.dao().as_slice()[8..16].try_into()?);
    ensure!(r > 0);
    Ok(r)
}

pub(super) fn build_redemption(
    contracts: &Contracts,
    deposit: &Value,
    withdrawal: &Value,
) -> Result<(Value, EpochNumberWithFraction)> {
    let start = header(&deposit["header"])?;
    let ready = header(&withdrawal["header"])?;
    let epoch = start.epoch();
    // This trial starts and prepares in one epoch, so exactly one DAO
    // period applies at the deposit's original fractional position.
    ensure!(epoch.number() == ready.epoch().number() && ready.epoch() > epoch);
    let target = EpochNumberWithFraction::new(epoch.number() + 180, epoch.index(), epoch.length());
    let request = &withdrawal["tx"]["outputs"][0];
    let output_cell: packed::CellOutput =
        serde_json::from_value::<ckb_jsonrpc_types::CellOutput>(request.clone())?.into();
    let occupied = output_cell.occupied_capacity(Capacity::bytes(8)?)?.as_u64();
    let capacity: u64 = output_cell.capacity().unpack();
    ensure!(occupied == 102 * SHANNONS && capacity == DEPOSIT);
    let claimable = u128::from(capacity - occupied) * u128::from(rate(&ready)?) / u128::from(rate(&start)?);
    let maximum = occupied.checked_add(u64::try_from(claimable)?).context("withdrawal overflow")?;
    let mut tx = transaction(
        &[input(withdrawal, 0)],
        vec![output(maximum, &request["lock"])],
        vec!["0x".into()],
        vec![contracts.secp_dep.clone(), contracts.dao_dep.clone()],
        vec![hex0x(&witness(&[0; 65]))],
        vec![hex0x(start.hash().as_slice()), hex0x(ready.hash().as_slice())],
    )?;
    let since = 0x2000_0000_0000_0000u64 | target.full_value();
    tx["inputs"][0]["since"] = json!(format!("0x{since:x}"));
    Ok((tx, target))
}

fn mine(net: &CkbDevnet, target: EpochNumberWithFraction) -> Result<(Value, Value, Vec<Value>)> {
    let mut tip = net.rpc("get_tip_header", vec![])?;
    let mut checkpoints = Vec::new();
    // generate_epochs repeatedly processes ordinary block templates. Finish
    // with individual blocks so the two boundary headers are adjacent.
    let duration = EpochNumberWithFraction::new(1, 0, 1).full_value();
    while header(&tip)?.epoch().number() + 1 < target.number() {
        net.rpc("generate_epochs", vec![json!(format!("0x{duration:x}"))])?;
        let next = net.rpc("get_tip_header", vec![])?;
        let h = header(&next)?;
        ensure!(h.number() > header(&tip)?.number() && h.number() < 330_000);
        if h.epoch().number().is_multiple_of(10) || h.epoch().number() < 5 {
            eprintln!("mined {} at epoch {}", h.number(), h.epoch().number());
            checkpoints.push(json!({"hash":next["hash"],"number":next["number"],"epoch":next["epoch"]}));
        }
        tip = next;
    }
    let mut previous = tip.clone();
    for _ in 0..4000 {
        if header(&tip)?.epoch() >= target {
            break;
        }
        previous = tip;
        net.rpc("generate_block", vec![])?;
        tip = net.rpc("get_tip_header", vec![])?;
    }
    ensure!(header(&previous)?.epoch() < target && header(&tip)?.epoch() >= target);
    ensure!(tip["parent_hash"] == previous["hash"]);
    net.wait_tx_pool_tip("DAO maturity")?;
    Ok((previous, tip, checkpoints))
}

pub(super) fn redeem(
    net: &CkbDevnet,
    contracts: &Contracts,
    deposit: &Value,
    withdrawal: &Value,
    key: &SecretKey,
) -> Result<Value> {
    let (mut tx, target) = build_redemption(contracts, deposit, withdrawal)?;
    // The request and deposit have different occupied capacities. Resolve
    // both outpoints so the node accounts for the actual request Lock.
    let maximum = net.rpc(
        "calculate_dao_maximum_withdraw",
        vec![out_point(committed_transaction_hash(deposit)?, 0), out_point(committed_transaction_hash(withdrawal)?, 0)],
    )?;
    ensure!(tx["outputs"][0]["capacity"] == maximum);
    let unsigned = net.dry_run_rejects(&tx, "unsigned redemption", Some("Inputs[0].Lock"), Some(SECP), None)?;
    sign_group(&mut tx, 0, key, witness)?;
    let dry = net.dry_run(&tx)?;
    let reason = net
        .rpc("test_tx_pool_accept", vec![tx.clone()])
        .err()
        .context("premature DAO withdrawal admitted")?
        .to_string();
    ensure!(reason.contains("Immature(Inputs[0])"), "unexpected rejection {reason}");
    let (previous, tip, checkpoints) = mine(net, target)?;
    let accepted = net.rpc("test_tx_pool_accept", vec![tx.clone()])?;
    let mut paid = record(net, &tx, "withdraw matured DAO principal and interest")?;
    paid["first_mature_tip"] = tip;
    paid["previous_tip"] = previous;
    paid["checkpoints"] = json!(checkpoints);
    paid["immature_rejection"] = json!(reason);
    paid["mature_acceptance"] = accepted;
    paid["unsigned_control"] = unsigned;
    paid["maximum"] = maximum;
    paid["before_maturity_dry_run"] = dry;
    Ok(paid)
}
