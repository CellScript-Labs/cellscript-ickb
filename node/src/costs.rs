//! Rebuild the actual settlement context. Costs belong to these exact input Cells.
use super::*;
use ckb_testtool::{ckb_script::ScriptGroupType, context::Context as Vm};
use cost_measurement::{CycleObservation, measure_group};

#[allow(dead_code)]
#[path = "../../.deps/cellscript/tests/support/cost_measurement.rs"]
pub(super) mod cost_measurement;
#[path = "../../.deps/cellscript/tests/support/cost_trace.rs"]
pub(super) mod cost_trace;

pub(super) fn unpack(raw: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(raw.clone())?.into())
}

pub(super) fn insert(vm: &mut Vm, raw: &Value, receipt: &Value) -> Result<packed::Transaction> {
    let tx = unpack(raw)?;
    let hash = tx.calc_tx_hash();
    ensure!(receipt["tx_hash"] == hex0x(hash.as_slice()));
    for (i, cell) in tx.raw().outputs().into_iter().enumerate() {
        let out = packed::OutPoint::new(hash.clone(), u32::try_from(i)?);
        ensure!(vm.get_cell(&out).is_none());
        let data = tx.raw().outputs_data().get(i).context("output data")?.raw_data();
        vm.create_cell_with_out_point(out, cell, data);
    }
    Ok(tx)
}

pub fn settlement(run: &Value, programs: &[Vec<u8>; 3]) -> Result<[u64; 3]> {
    let mut vm = Vm::new_with_deterministic_rng();
    let mut deployment = run["deployment"]["tx"].clone();
    for (i, elf) in programs.iter().enumerate() {
        deployment["outputs_data"][i] = json!(hex0x(elf));
    }
    insert(&mut vm, &deployment, &run["deployment"])?;
    let post = insert(&mut vm, &run["posted"]["tx"], &run["posted"])?;
    let filled = &run["filled"];
    let tx = unpack(&filled["tx"])?.into_view();
    let limit = 100_000_000;
    let total = vm.verify_tx(&tx, limit)?;
    ensure!(filled["cycles"] == format!("0x{total:x}"), "recorded cycles disagree with the reconstructed settlement");
    let orders = post.raw().outputs();
    let sell = orders.get(0).context("limit order")?;
    let buy = orders.get(1).context("DEX order")?;
    let token = sell.type_().to_opt().context("token")?;
    let mut costs = [0; 3];
    for (i, (script, role)) in
        [(sell.lock(), ScriptGroupType::Lock), (buy.lock(), ScriptGroupType::Lock), (token, ScriptGroupType::Type)]
            .iter()
            .enumerate()
    {
        let result = measure_group(&vm, &tx, script, *role, limit);
        let CycleObservation::Measured { cycles, exit_code: 0 } = result.observation else {
            bail!("settlement group {i}: {result:?}")
        };
        costs[i] = cycles;
    }
    ensure!(costs.iter().sum::<u64>() == total);
    eprintln!("Settlement {} {costs:?} = {total}", filled["tx_hash"]);
    Ok(costs)
}
