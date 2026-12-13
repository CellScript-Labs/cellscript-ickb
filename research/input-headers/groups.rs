// SPDX-License-Identifier: MIT
// Included by the pinned Logic receipt verifier in an isolated checkout.
fn observe_refusal(vm: &Vm, raw: &Value, contracts: &Contracts, code: &[Vec<u8>; 2], index: usize, first: i64) -> Result<()> {
    let (step, role) = match index {
        3 => ("mint-missing-header", ScriptGroupType::Type),
        5 => ("mint-other-identity", ScriptGroupType::Type),
        10 => ("withdrawal-missing-header", ScriptGroupType::Lock),
        _ => return Ok(()),
    };
    let tx = unpack(raw)?.into_view();
    let logic: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(contracts.logic.clone())?.into();
    let mut groups = vec![(logic, role, if index == 5 { 11 } else { i8::try_from(first)? }, &code[0])];
    if index == 5 {
        let token = tx.outputs().get(0).context("missing output")?.type_().to_opt().context("missing token")?;
        groups.push((token, ScriptGroupType::Type, -52, &code[1]));
        groups.sort_by_key(|(script, ..)| script.calc_script_hash().raw_data());
    } else {
        ensure!(tx.header_deps().is_empty());
    }
    ensure!(first == i64::from(groups[0].2));
    for (position, (script, role, expected, elf)) in groups.into_iter().enumerate() {
        let trace = cost_trace::measure(vm, &tx, &script, role, LIMIT);
        ensure!(trace.status == "measured" && trace.exit_code == Some(expected), "{step}: {:?}", trace.unavailable_reason);
        let [machine] = trace.vms.as_slice() else { bail!("expected one rejecting VM") };
        ensure!(sha256_hex(elf) == format!("0x{}", machine.program_sha256));
        let observation = json!({
            "step":step, "role":if index == 10 { "lock" } else { "type" },
            "first":position == 0,"exit":expected,
            "tx_hash":hex0x(tx.hash().as_slice()),"script_hash":hex0x(script.calc_script_hash().as_slice()),
            "elf_sha256":sha256_hex(elf),"elf_bytes":elf.len(),
            "cycles":trace.authoritative_cycles.context("missing rejecting group cycles")?,
            "instructions":machine.instructions.values().sum::<u64>(),
            "load_header":machine.syscalls.get(&2072).copied().unwrap_or(0),
            "stack_bytes":machine.observed_stack_bytes,"touched_guest_page_bytes":machine.touched_guest_page_bytes,
        });
        eprintln!("REFUSAL_GROUP {observation}");
    }
    Ok(())
}
