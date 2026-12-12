# Reproducing the iCKB comparison


[Run the group comparison with the public compiler](HISTORY.md) for the self-contained path. The instructions below document the original measurements.

> Historical method. The local compiler revision 3ebcd53b was unavailable
> from the public remote at review time. Use the [standalone check](../README.md)
> for the public compiler pin. The transcript below documents the original
> environment and requires a separate disposable compiler checkout with the
> recorded overlay. Do not run these experiments inside a working compiler tree.
[Findings](ICKB_MIGRATION.md) · [Raw group records](ickb-groups.tsv) · [Feedback](../CELLSCRIPT_FEEDBACK.md)

Run the Bash blocks in order from the parent checkout with the benchmark
submodule initialized, Git history available, the normal CKB and SDK siblings,
Rust toolchains, GNU tools and jq. Use independent target directories.
A shared target produced a stale 105-test binary for the closure snapshot.
The run was discarded. All three compiler lockfiles select `ckb-testtool`
1.1.1, `ckb-script` 1.1.0 and `ckb-vm` 0.24.14. No live chain is needed.

## Current checks and preserved history

```bash
set -euo pipefail
unset CARGO_TARGET_DIR RUSTUP_TOOLCHAIN
root=$PWD
mkdir -p target
out=$(mktemp -d "$root/target/ickb-replay.XXXXXXXX")
work=$(realpath "$(mktemp -d ../.cellscript-ickb.XXXXXXXX)")
child=9120a799eec0636f863fc11617a6e5f37bae1505
test "$(git -C tests/benchmarks rev-parse HEAD)" = "$child"
cargo test --locked -p cellscript --test ickb_benchmark --test ickb_diff -- --test-threads=1
cargo run --locked -p cellscript --bin cellc -- verify-ckb-fixtures tests/benchmarks/ickb_diff/claim_manifest.json --json
cargo test --locked -p cellscript --test ickb_diff measurement::export_candidate_matrix -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$out/export.log"
candidate=$(sed -n 's/^.*unapproved candidate: //p' "$out/export.log")
jq -en --slurpfile a tests/benchmarks/ickb_diff/matrix.json --slurpfile b "$candidate" '
  def stable: .rows | map(del(.execution.transaction_context_sha256)) | sort_by(.scenario);
  ($b[0].equivalence_status == "NOT_PROVEN") and ($b[0].production_equivalence_claim == false)
  and ($b[0].rows | length == 187) and (($a[0] | stable) == ($b[0] | stable))'
sha256sum tests/benchmarks/ickb_diff/{matrix,claim_manifest}.json
ln -s "$(realpath ../ckb-sdk-rust)" "$work/ckb-sdk-rust"
ln -s "$(realpath ../ckb)" "$work/ckb"
for pair in old:91ac6e73d23022ebfdeb61bf8fc4296d6199abc1 closure:36c4c3664f9c15cb132de8bac9301c0cb8c5e99e current:3ebcd53b3ccdc004ea1a9878631c065d0890edfc; do
  version=${pair%:*}
  mkdir "$work/$version"
  git archive "${pair#*:}" | tar -x -C "$work/$version"
done
mkdir -p "$work/current/tests/benchmarks"
git -C tests/benchmarks archive "$child" | tar -x -C "$work/current/tests/benchmarks"
for version in old closure current; do
  (cd "$work/$version" && RUSTUP_TOOLCHAIN=1.97.1 cargo test --locked -p cellscript --test ickb_benchmark --test ickb_diff -- --test-threads=1)
done
```

Expected file SHA-256 values are
`6cecc82e4ccaa9de955c60be9243cbd696ecf60551209d81df1ce2668f8bb409`
(matrix) and `034bc6b427522245c9fdbbe900ee1cd40ad23bb77e8eee88c9c1cfc6abbef305`
(manifest). The comparison excludes dynamic context hashes only in memory.
Retain the unmodified raw files.

## Independent upstream check

```bash
original=f7bbf7fe691d449a68a4b973d3102b7af28b2c9b
reviewed=454cfa966052a621c4e8b67001718c29ee8191a2
audit=31d593f163fc03ad2936976ccd9cafa514cc7252
latest=567e95c96883b3daa69ba6ad41f89b4df4f1cd46
up="$out/upstream"
git clone --no-checkout https://github.com/ickb/contracts.git "$up"
git -C "$up" checkout --detach "$latest"
git -C "$up" diff --exit-code "$original" "$latest" -- scripts/contracts scripts/build scripts/deployment schemas
bins=tests/benchmarks/ickb_diff/original_binaries
sha256sum "$bins"/*
for rev in "$original" "$reviewed" "$audit" "$latest"; do
  for key in ickb_logic limit_order owned_owner xudt; do
    git -C "$up" show "$rev:scripts/build/release/$key" | cmp - "$bins/$key"
  done
done
for rev in "$original" "$audit"; do
  mkdir "$work/$rev"
  git -C "$up" archive "$rev" | tar -x -C "$work/$rev"
done
# Preserve both original assertion failures. A missing debug binary is a different error.
if (cd "$work/$original/scripts/tests" && CAPSULE_TEST_ENV=release cargo test --locked) > "$out/original.log" 2>&1; then
  echo "Unexpected success at the original pin" >&2
  exit 1
fi
grep -F 'FAILED. 0 passed; 2 failed' "$out/original.log"
grep -E '^pass verification: .*see error code 5 ' "$out/original.log"
grep -E '^error_string: .*see error code 6 .*expected_error_code: 5' "$out/original.log"
(cd "$work/$audit/scripts/tests" && CAPSULE_TEST_ENV=release cargo test --locked)
(cd "$up/scripts/tests" && CAPSULE_TEST_ENV=release cargo test --locked)
cp "$up"/scripts/build/release/{ickb_logic,limit_order,owned_owner,xudt} "$work/current/$bins/"
(cd "$work/current" && RUSTUP_TOOLCHAIN=1.97.1 cargo test --locked -p cellscript --test ickb_diff -- --test-threads=1)
(cd "$up/scripts/vector-gen" && RUSTUP_TOOLCHAIN=1.95.0 cargo run --locked --release -- "$out/protocol_vectors.json")
sha256sum "$out/protocol_vectors.json"
jq -r '.depositToIckb[] | [.arDecimal,.unoccupiedShannons,.expectedIckb] | @tsv' "$out/protocol_vectors.json" | cmp - tests/ickb_diff/deposit_vectors.tsv
jq -r '
.limitOrderMatch[]
| select(.verdict != "InvalidMatch")
| select((.input.ckb|tonumber) - (.input.ckbUnoccupied|tonumber) ==
         (.output.ckb|tonumber) - (.output.ckbUnoccupied|tonumber))
| (if (.input.ckb|tonumber) > (.output.ckb|tonumber) then .ckbToUdt else .udtToCkb end) as $ratio
| [.input.ckb, .input.udt, .output.ckb, .output.udt, $ratio.ckbMul, $ratio.udtMul, .verdict] | @tsv
' "$out/protocol_vectors.json" | cmp - tests/ickb_diff/order_value_vectors.tsv
```

Generated JSON SHA-256 was
`efe11c60a329ad41526c47238099d53deec39d813b749cf024b4003b5a84bfe0`.
Keep decimal strings for wide amounts. The only numerical conversions above
are for capacity comparisons on these bounded inputs. Preserve upstream order
and duplicate boundary vectors. The TSVs are projections of this pin.

## Whole models

Use the same file in both policy checks. A failed diagnostic must match
the reported `PP0150` obligations. Inspect any other error separately.

```bash
for version in old current; do
  (
    cd "$work/$version"
    export RUSTUP_TOOLCHAIN=1.97.1
    cargo build --locked -p cellscript --bin cellc
    flags=()
    if [ "$version" = current ]; then flags=(--artifact-assurance independent); fi
    for spec in tests/benchmarks/ickb_specs/*.cell; do
      elf="$out/$version-$(basename "$spec" .cell).elf"
      wc -c "$spec"
      awk '!/^[[:space:]]*(\/\/|$)/ {n++} END {print n}' "$spec"
      target/debug/cellc "$spec" --target riscv64-elf --target-profile ckb "${flags[@]}" -o "$elf"
      wc -c "$elf"
      jq '.runtime.proof_plan | group_by(.status) | map([.[0].status,length])' "$elf.meta.json"
      if [ "$version" = current ]; then
        target/debug/cellc verify-artifact "$elf" --verify-sources --json
      fi
      expected=0
      case "$version/${spec##*/}" in
        */ickb_logic.cell) expected=7 ;;
        current/limit_order.cell) expected=2 ;;
      esac
      if target/debug/cellc verify-artifact "$elf" --production --primitive-strict 0.16 --json > "$elf.policy" 2>&1; then
        test "$expected" = 0
      else
        test "$expected" -gt 0
        test "$(grep -o PP0150 "$elf.policy" | wc -l)" -eq "$expected"
      fi
    done
  )
done
```

## Observing the same selected groups in all three snapshots

The following one-off instrumentation only edits the disposable archives.
It uses the current repository's existing observer and scheduler, checks
the executed ELF hash and success, and leaves the ordinary differential
assertions in place. The exported rows include the two 0.17 mint inputs
excluded from cost comparisons. Each archive is instrumented once.

```bash
cat > "$out/trace.rs" <<'RS'

#[path = "support/cost_trace.rs"]
mod cost_trace;

fn observe_ickb(context: &mut ckb_testtool::context::Context, tx: &TransactionView, code: &packed::OutPoint, elf: &[u8]) {
    use ckb_testtool::ckb_script::ScriptGroupType::{Lock, Type};
    let script = context.build_script(code, Bytes::default()).unwrap();
    let input = tx.inputs().into_iter().map(|i| context.cells[&i.previous_output()].0.clone()).collect::<Vec<_>>();
    let mut groups = Vec::new();
    if input.iter().any(|c| c.lock() == script) {
        groups.push(Lock);
    }
    if input.into_iter().chain(tx.outputs()).any(|c| c.type_().to_opt().as_ref() == Some(&script)) {
        groups.push(Type);
    }
    assert!(!groups.is_empty());
    for role in groups {
        let trace = cost_trace::measure(context, tx, &script, role, 100_000_000);
        assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
        assert_eq!(trace.exit_code, Some(0));
        let [vm] = trace.vms.as_slice() else { panic!("expected one VM") };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
        eprintln!("ICKB_GROUP {}", json!({
            "test":std::thread::current().name(), "role":role.to_string(),
            "sha256":vm.program_sha256, "elf":elf.len(), "cycles":trace.authoritative_cycles,
            "stack":vm.observed_stack_bytes, "pages":vm.touched_guest_page_bytes
        }));
    }
}
RS
for version in old closure current; do (
  export RUSTUP_TOOLCHAIN=1.97.1
  cd "$work/$version"
  files=(tests/ickb_diff.rs)
  if [ -d tests/ickb_diff ]; then
    files=(tests/ickb_diff/*_execution.rs)
    inventory=tests/ickb_diff/measured_cases.rs
  else
    inventory=tests/ickb_diff.rs
    cp "$work/current"/tests/support/{cost_trace,cost_measurement,memory_observer}.rs tests/support/
    echo '#[path = "support/cost_measurement.rs"] mod cost_measurement;' >> tests/ickb_diff.rs
  fi
  cat "$out/trace.rs" >> tests/ickb_diff.rs
  sed -i -E '/^fn run_cellscript_(deposit_phase1_with_input_capacity(_program_receipt_data_and_all_shapes|_and_program)|dao_withdrawal_with_program|dao_(two|three)_input_withdrawal|mint_from_receipt_with_header_dep_and_receipt_data_mode|receipt_group_mint|limit_order_(udt_to_ckb_)?fulfillment(_with_master_binding_and_output_data_mode)?|owned_owner(_output_pair)?)\(/,/^\}/ {
    s/out_point\(cellscript_out_point\)/out_point(cellscript_out_point.clone())/g
    /let run =/i\    observe_ickb(\&mut context, \&tx, \&cellscript_out_point, \&cellscript_elf);
  }' "${files[@]}"
  for repeat in first second; do
    mapfile -t cases < <(sed -nE 's/^fn (differential_.*both_accept|differential_deposit_phase1_original_and_cellscript_agree)\(.*/\1/p' "$inventory")
    expected=37
    if [ "$version" = old ]; then expected=13; fi
    test "${#cases[@]}" = "$expected"
    cargo test --locked -p cellscript --features vm-runner --test ickb_diff -- --exact --nocapture --test-threads=1 "${cases[@]}" > "$out/$version-groups.log" 2>&1
    grep -F "test result: ok. $expected passed" "$out/$version-groups.log"
    sed -n 's/^.*ICKB_GROUP //p' "$out/$version-groups.log" | jq -sc 'sort_by(.test,.role)' > "$out/$version-all.json"
    jq -e --argjson n "$expected" 'length == ($n+1) and (unique_by(.test)|length) == $n and (unique_by(.test,.role)|length) == length' "$out/$version-all.json"
    if [ "$repeat" = first ]; then
      cp "$out/$version-all.json" "$out/$version-first.json"
    else
      cmp "$out/$version-first.json" "$out/$version-all.json"
    fi
  done
); done
{
  printf 'snapshot\ttest\trole\telf_sha256\telf_bytes\tgroup_cycles\tobserved_stack_bytes\ttouched_guest_page_bytes\n'
  for version in old closure current; do
    jq -r --arg version "$version" '.[] | [$version,.test,.role,.sha256,.elf,.cycles,.stack,.pages] | @tsv' "$out/$version-all.json"
  done
} | cmp - docs/reports/0.40/ickb-groups.tsv
```

For matched costs, join matrix `rows` by `scenario` with `full_differential`
true. Compare the stable fields described in the [review](ICKB_MIGRATION.md).
Restrict successful tests to the same name and role on each side, excluding
`differential_mint_from_receipt_both_accept` and
`differential_receipt_group_exact_mint_both_accept` only in the 0.17
comparison. For each selected list, use `map(.cycles) | add`,
`unique_by(.sha256) | map(.elf) | add`, `map(.stack) | max` and
`map(.pages) | max`. Whole-transaction totals come directly from the
matched matrix execution records. Keep output files and archives separate
from the benchmark repository.
