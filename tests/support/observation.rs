use super::*;

pub(super) fn observe(
    context: &Context,
    tx: &TransactionView,
    script: &packed::Script,
    role: ScriptGroupType,
    elf: &[u8],
    expected: bool,
) -> Value {
    let max = 100_000_000;
    let verdict = context.verify_tx(tx, max);
    let observed = cost_trace::measure(context, tx, script, role, max);
    assert_eq!(observed.status, "measured", "{:?}", observed.unavailable_reason);
    assert_eq!(verdict.is_ok(), expected, "whole transaction: {verdict:?}");
    assert_eq!(observed.exit_code == Some(0), expected, "group: {:?}", observed.exit_code);
    let [vm] = observed.vms.as_slice() else { panic!("expected exactly one VM") };
    assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
    assert!(observed.authoritative_cycles.unwrap() > 0);
    let lock = packed::Script::new_builder().args(Bytes::from(vec![0; 20]).pack()).build();
    let code = packed::CellOutput::new_builder().lock(lock).build();
    let occupied = code.occupied_capacity(ckb_testtool::ckb_types::core::Capacity::bytes(elf.len()).unwrap()).unwrap();
    assert_eq!(occupied.as_u64(), (elf.len() as u64 + 61) * 100_000_000);
    json!({
        "code_cell_shannons": occupied.as_u64(),
        "elf_sha256": vm.program_sha256, "elf_bytes": elf.len(),
        "exit": observed.exit_code, "group_cycles": observed.authoritative_cycles,
        "stack_bytes": vm.observed_stack_bytes, "touched_bytes": vm.touched_guest_page_bytes,
        "tx_bytes": tx.data().as_slice().len(), "script_hash": hex::encode(script.calc_script_hash().as_slice()),
    })
}
