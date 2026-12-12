//! Re-run successful historical probes while leaving the reviewed matrix intact.
//! The ordinary tests still verify their full transactions and matrix records.
use super::*;
use ckb_testtool::{
    ckb_script::ScriptGroupType::{Lock, Type},
    context::Context,
};
use std::cell::RefCell;

struct Trial {
    name: &'static str,
    rows: Vec<String>,
}
thread_local! {
    static ACTIVE:RefCell<Option<Trial>>=const {RefCell::new(None)};
}
struct Scope;
impl Drop for Scope {
    fn drop(&mut self) {
        ACTIVE.with(|slot| {
            slot.take();
        });
    }
}

pub(super) fn observe(context: &mut Context, tx: &TransactionView, code: &packed::OutPoint, elf: &[u8]) {
    ACTIVE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(trial) = guard.as_mut() else { return };
        let script = context.build_script(code, Bytes::new()).expect("scenario script");
        let cells = tx.inputs().into_iter().map(|i| context.cells[&i.previous_output()].0.clone()).collect::<Vec<_>>();
        let lock = cells.iter().any(|cell| cell.lock() == script);
        let ty = cells.into_iter().chain(tx.outputs()).any(|cell| cell.type_().to_opt().as_ref() == Some(&script));
        assert!(lock || ty, "{}", trial.name);
        for (role, present) in [(Lock, lock), (Type, ty)] {
            if !present {
                continue;
            }
            let trace = cost_trace::measure(context, tx, &script, role, 100_000_000);
            assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
            assert_eq!(trace.exit_code, Some(0));
            let [vm] = trace.vms.as_slice() else { panic!("expected one VM for {}", trial.name) };
            assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
            let cycles = trace.authoritative_cycles.unwrap();
            assert!(cycles > 0 && vm.observed_stack_bytes > 0 && vm.touched_guest_page_bytes > 0);
            trial.rows.push(format!(
                "public\t{}\t{role}\t{}\t{}\t{cycles}\t{}\t{}",
                trial.name,
                vm.program_sha256,
                elf.len(),
                vm.observed_stack_bytes,
                vm.touched_guest_page_bytes
            ));
        }
    });
}

#[test]
fn public_groups_match_the_frozen_case_inventory() {
    let mut archive = include_str!("../../docs/ickb-groups.tsv").lines();
    let header = archive.next().unwrap();
    let selected = archive
        .filter_map(|row| row.strip_prefix("current\t"))
        .map(|row| {
            let mut fields = row.split('\t');
            (fields.next().unwrap(), fields.next().unwrap())
        })
        .collect::<BTreeSet<_>>();
    let cases = selected.iter().map(|&(name, _)| name).collect::<BTreeSet<_>>();
    assert_eq!((cases.len(), selected.len()), (37, 38));
    let mut rows = vec![];
    for (name, test) in measured_inventory().filter(|(name, _)| cases.contains(name)) {
        let _scope = Scope;
        ACTIVE.with(|slot| assert!(slot.replace(Some(Trial { name, rows: vec![] })).is_none()));
        test();
        let trial = ACTIVE.with(|slot| slot.take().unwrap());
        assert!(!trial.rows.is_empty(), "missing group {name}");
        rows.extend(trial.rows);
    }
    rows.sort();
    let actual = rows
        .iter()
        .map(|row| {
            let mut fields = row.split('\t').skip(1);
            (fields.next().unwrap(), fields.next().unwrap())
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(selected, actual);
    assert_eq!(rows.len(), selected.len());
    let tsv = format!("{header}\n{}\n", rows.join("\n"));
    std::fs::create_dir_all("target").unwrap();
    std::fs::write("target/public-groups.tsv", &tsv).unwrap();
    let reference = include_str!("../../docs/ickb-groups.tsv")
        .lines()
        .filter_map(|line| line.strip_prefix("current\t"))
        .map(|row| format!("public\t{row}"))
        .collect::<Vec<_>>();
    assert_eq!(rows, reference, "public group measurements drifted from the review snapshot");
}
