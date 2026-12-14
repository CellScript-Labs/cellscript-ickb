// SPDX-License-Identifier: MIT
// Both trace and signed transaction verification run in the Rust driver.
// Cross-check their exported identities, costs and coverage here.
import {strict as assert} from 'node:assert'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {resolve, join} from 'node:path'
import {pathToFileURL} from 'node:url'

const [dir, variant, fresh] = process.argv.slice(2)
const read = path => readFileSync(path, 'utf8').trim()
const json = path => JSON.parse(read(path))
const hash = path => '0x' + createHash('sha256').update(readFileSync(path)).digest('hex')
const rows = file => read(file).split('\n').map(line => JSON.parse(line))
const arms = ['original', 'cellscript']
const names = ['deposit', 'mint', 'transfer', 'withdrawal']
const roles = ['type', 'type', null, 'lock']
const receiptFile = 'signed-dual-data2.json'
const lab = import.meta.dirname

if (variant === 'pair') {
  const [first, repeat] = ['first', 'repeat'].map(name => json(join(dir, name, receiptFile)))
  assert.deepEqual(first.network, repeat.network)
  for (const arm of arms) {
    assert.notEqual(first[arm].deployment.tx.outputs[2].lock.args, repeat[arm].deployment.tx.outputs[2].lock.args)
    for (const key of ['deployment', ...names]) assert.notEqual(first[arm][key].tx_hash, repeat[arm][key].tx_hash)
  }
  const costs = name => rows(join(dir, name, 'node.jsonl')).map(({tx_hash, ...metrics}) => metrics)
  assert.deepEqual(costs('first'), costs('repeat'))
  console.log('Independent keys and transactions, identical group execution measurements')
  process.exit(0)
}

assert(['node', 'control'].includes(variant))
const receipt = json('docs/' + receiptFile)
assert.equal(receipt.revision, read('node/ckb.rev'))
if (variant === 'node') {
  assert.equal(receipt.binary_sha256, fresh === '1' ? hash(process.env.CKB_BIN) : '0x4920513cd602d55393c860a20502a1b20b472a8d5b81d06f63579933585c21bb')
}
const all = rows(join(dir, variant + '.jsonl'))
assert.equal(all.length, 14)
for (const [index, arm] of arms.entries()) {
  const run = receipt[arm]
  const [deposit, mint, withdrawal, missingType, a, b, missingLock] = all.slice(index * 7, index * 7 + 7)
  assert.equal(run.rejected.length, 12)
  assert.equal(run.units, receipt.original.units)
  for (const row of [deposit, mint, withdrawal, missingType, missingLock]) assert.equal(row.elf_sha256, run.code_sha256[0])
  for (const [step, row] of [['deposit', deposit], ['mint', mint], ['withdrawal', withdrawal]]) {
    assert.equal(row.step, step)
    assert.equal(row.tx_hash, run[step].tx_hash)
    assert.equal(row.role, step === 'withdrawal' ? 'lock' : 'type')
    assert.equal(row.deployment_ckb, row.elf_bytes + 100)
  }
  for (const [row, position, role] of [[missingType, 3, 'type'], [missingLock, 10, 'lock']]) {
    const control = run.rejected[position]
    assert.deepEqual(control.tx.header_deps, [])
    assert.equal(control.expected.error_code, 2)
    assert.equal(row.exit, control.expected.error_code)
    assert.equal(row.role, role)
    assert.equal(row.load_header, 1)
    assert.equal(row.first, true)
  }
  assert.equal(a.tx_hash, b.tx_hash)
  assert(a.script_hash < b.script_hash)
  assert(a.first && !b.first)
  assert.equal(a.exit, run.rejected[5].expected.error_code)
  for (const row of [a, b]) {
    assert.equal(row.step, 'mint-other-identity')
    assert.equal(row.role, 'type')
  }
  const logic = [a, b].find(row => row.elf_sha256 === run.code_sha256[0])
  const token = [a, b].find(row => row.elf_sha256 === run.code_sha256[1])
  assert.equal(logic.exit, 11)
  assert.equal(token.exit, -52)
  assert.equal(logic.script_hash, mint.script_hash)
  assert.equal(deposit.load_header, 0)
  for (const row of [mint, withdrawal, logic]) assert.equal(row.load_header, index && variant === 'control' ? 2 : 1)
}
if (variant === 'control') process.exit(0)

const control = rows(join(dir, 'control.jsonl'))
// The other deployment supplies xUDT's owner argument in the cross-mint.
for (const i of [0, 1, 2, 3, 4, 5, 6]) {
  const old = control[i]
  const expected = {...old, tx_hash: all[i].tx_hash}
  if (old.exit === -52) {
    assert.notEqual(all[i].script_hash, old.script_hash)
    expected.script_hash = all[i].script_hash
  }
  assert.deepEqual(all[i], expected)
}
for (const [i, cycles, instructions] of [[7, 20, 0], [8, -468, 11], [9, -472, 7], [10, 46, 20], [13, 42, 16]]) {
  assert.equal(all[i].cycles - control[i].cycles, cycles)
  assert.equal(all[i].instructions - control[i].instructions, instructions)
  assert.equal(all[i].stack_bytes - control[i].stack_bytes, 64)
  assert.equal(all[i].touched_guest_page_bytes, control[i].touched_guest_page_bytes)
  assert.equal(all[i].elf_bytes - control[i].elf_bytes, 80)
}

// The deployment identity changes script order. Compare by role as well as order.
assert.deepEqual(control.slice(11, 13).map(row => row.exit), [-52, 11])
assert.deepEqual(all.slice(11, 13).map(row => row.exit), [11, -52])
assert.equal(all[11].cycles - control[12].cycles, -468)
assert.equal(all[12].cycles, control[11].cycles)
for (const arm of arms) assert.equal(receipt[arm].rejected[5].expected.error_code, 11)

const base = 'target/logic-review-dual-data2'
const ledger = json(join(dir, 'evidence.json'))
assert.equal(ledger.compiler, read(join(lab, 'compiler.rev')))
assert.equal(ledger.public_compiler, ledger.compiler)
assert.equal(ledger.sdk, read('research/logic-admission/sdk.rev'))
assert.equal(ledger.receipt_sha256, hash('docs/' + receiptFile))
assert.equal(ledger.logic_source_sha256, hash(join(lab, 'logic.cell')))
assert.equal(ledger.logic_elf_sha256, hash(base + '/receipt.elf'))
assert.equal(ledger.logic_elf_sha256, receipt.cellscript.code_sha256[0])
assert.equal(ledger.logic_hash_type, 'data2')
assert.equal(receipt.cellscript.mint.tx.outputs[0].type.args, ledger.logic_script_hash + '00000080')
assert.deepEqual(ledger.effects, json('research/dual-sdk/first.json').effects)
assert.equal(ledger.strict_issues, 0)
assert.equal(ledger.proof_records, 56)
assert.deepEqual(ledger.steps.map(step => step.step), names)
assert.deepEqual(ledger.steps.map(step => step.bytes), [640, 562, 493, 716])
for (const mode of ['developer', 'architect']) {
  const meta = json(base + (mode === 'developer' ? '/ordinary.json' : '/metadata.json'))
  const templates = meta.typed_semantics.generic_declarations.declarations
  assert.deepEqual(templates.map(t => [t.module, t.name, t.kind, t.visibility]), [['ickb::logic', 'Option', 'enum', 'private']])
  assert(!meta.public_interface.types.some(t => t.name === 'Option'))
  const entry = meta.typed_semantics.foundation.entry_contract
  assert.equal(entry.script_role, 'lock-and-type')
  assert.equal(entry.trigger, 'lock-or-type-group')
  assert.equal(entry.exact_entry, 'action:verify')
  const plan = meta.runtime.proof_plan
  assert.equal(plan.length, 56)
  assert.equal(plan.filter(p => p.category === 'failure-abi').length, 2)
  for (const p of plan) {
    assert(p.on_chain_checked && p.codegen_coverage_status === 'covered')
    if (p.category === 'failure-abi') {
      assert.equal(p.status, 'checked')
      assert.equal(p.feature, 'ickb::logic::HeaderError::Missing')
      assert.deepEqual(p.input_output_relation_checks, ['let Option__mono__753634::Some(rate) = dao::try_input_accumulated_rate(cell)'])
      assert(p.on_chain_checked_obligations.includes('nonzero-terminal-exit:2'))
    } else assert.equal(p.status, 'ckb-runtime')
  }
  const queries = meta.runtime.ckb_runtime_accesses.filter(a => a.syscall === 'LOAD_HEADER')
  assert.equal(queries.length, 2)
  for (const q of queries) {
    assert.equal(q.operation, 'dao-try-input-accumulated-rate')
    assert.equal(q.provenance.source.resolved_source, 'Input')
  }
  const sdk = await import(pathToFileURL(resolve(base, mode + '-sdk/src/index.ts')))
  assert.equal(sdk.encodeEntryWitness('action', 'verify', []).length, 0)
  assert.throws(() => sdk.encodeEntryWitness('lock', 'verify', []), /no declared entry/)
  for (const [i, step] of ledger.steps.entries()) {
    const tx = receipt.cellscript[step.step]
    assert.equal(step.node_status, 'committed')
    assert.equal(step.tx_hash, tx.tx_hash)
    assert.equal(step[mode].admitted, !!roles[i])
    if (!roles[i]) continue
    assert.equal(step[mode].assurance, mode === 'developer' ? 'compiled-source' : 'independent')
    const group = step[mode].materialized_group
    assert.deepEqual(group, step.developer.materialized_group)
    assert.equal(group.script_role, roles[i])
    assert.equal(group.script_hash, ledger.logic_script_hash)
    assert.deepEqual(tx.tx.cell_deps[group.code_cell_dep_index].out_point, {tx_hash: ledger.deployment, index:'0x0'})
    assert.equal(step.controls.wrong_recipe_location, true)
    assert.equal(step.controls.stale_signature_commitment, true)
    assert.equal(step.controls.assurance_mixing, true)
    if (i === 1 || i === 3) assert.equal(step.controls.missing_claimed_header, 'PB211')
  }
}
console.log('Checked both Logic roles, three signed reconstructions per mode, two mapped header failures and both refusing Type groups')
