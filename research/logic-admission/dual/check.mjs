// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'

const read = path => readFileSync(path, 'utf8')
const json = path => JSON.parse(read(path))
const hash = path => '0x' + createHash('sha256').update(readFileSync(path)).digest('hex')
const base = 'target/logic-review-dual-data2'
const lab = 'research/logic-admission/dual'
const ledger = json(`${base}/evidence.json`)
const signed = 'docs/signed-dual-data2.json'
const receipt = json(signed)
const upstream = json('docs/logic-upstream.json')
assert.equal(ledger.compiler, read(`${lab}/compiler.rev`).trim())
assert.equal(ledger.receipt_sha256, hash(signed))
assert.equal(ledger.logic_source_sha256, hash('src/logic.cell'))
assert.equal(ledger.logic_source_sha256, '0x' + upstream.source_sha256)
assert.equal(ledger.logic_elf_sha256, hash(`${base}/receipt.elf`))
assert.equal(ledger.logic_hash_type, 'data2')
assert.equal(receipt.cellscript.mint.tx.outputs[0].type.args, ledger.logic_script_hash + '00000080')
assert.notEqual(ledger.token_script_hash, json('research/logic-admission/withdrawal-data2.json').token_script_hash)
assert.deepEqual(ledger.effects, upstream.effects)
assert.equal(ledger.effects.context_reads.length, 14)
assert.equal(ledger.strict_issues, 0)
const meta = json(`${base}/metadata.json`)
const ordinary = json(`${base}/ordinary.json`)
const entry = meta.typed_semantics.foundation.entry_contract
assert.equal(entry.script_role, 'lock-and-type')
assert.equal(entry.trigger, 'lock-or-type-group')
assert.equal(entry.exact_entry, 'action:verify')
assert.deepEqual(entry, ordinary.typed_semantics.foundation.entry_contract)
assert.deepEqual(meta.runtime.proof_plan, ordinary.runtime.proof_plan)
assert.equal(meta.runtime.proof_plan.length, ledger.proof_records)
assert.equal(ledger.proof_records, 56)
assert.equal(meta.runtime.proof_plan.filter(item => item.category === 'failure-abi').length, 2)
for (const item of meta.runtime.proof_plan) {
  assert.ok(item.on_chain_checked && item.codegen_coverage_status === 'covered')
  if (item.category === 'failure-abi') {
    assert.equal(item.status, 'checked')
    assert.equal(item.feature, 'ickb::logic::HeaderError::Missing')
    assert.ok(item.on_chain_checked_obligations.includes('nonzero-terminal-exit:2'))
  } else {
    assert.equal(item.status, 'ckb-runtime')
  }
}

const roles = { deposit: 'type', mint: 'type', transfer: null, withdrawal: 'lock' }
assert.deepEqual(ledger.steps.map(step => step.step), Object.keys(roles))
assert.deepEqual(ledger.steps.map(step => step.bytes), [640, 562, 493, 716])
for (const mode of ['developer', 'architect']) {
  const sdk = await import(`../../../${base}/${mode}-sdk/src/index.ts`)
  assert.deepEqual(sdk.entryWitnessContracts.entries, [{kind: 'action', name: 'verify', params: []}])
  assert.equal(sdk.encodeEntryWitness('action', 'verify', []).length, 0)
  assert.throws(() => sdk.encodeEntryWitness('lock', 'verify', []), /no declared entry/)
  for (const step of ledger.steps) {
    const name = step.step
    const role = roles[name]
    const manifest = json(`${base}/${name}-${mode}.json`)
    const slots = manifest.transaction.witnesses
    const tx = receipt.cellscript[name].tx
    assert.equal(slots.length, tx.witnesses.length)
    assert.equal(slots.length, role === 'lock' ? 2 : 1)
    for (const [index, slot] of slots.entries()) {
      const raw = tx.witnesses[index]
      if (role === 'lock' && index === 0) {
        assert.equal(slot.raw.bytes, '0x')
        assert.equal(raw, '0x')
      } else {
        const bytes = Buffer.from(raw.slice(2), 'hex')
        assert.equal(bytes.length, 85)
        assert.deepEqual(Object.keys(slot).sort(), ['lock', 'lock_bytes'])
        assert.equal(slot.lock_bytes, '0x' + bytes.subarray(20).toString('hex'))
      }
    }
    assert.equal(step[mode].admitted, Boolean(role))
    if (!role) {
      assert.equal(manifest.artifacts.length, 0)
      continue
    }
    if (mode === 'developer') assert.equal(manifest.artifacts[0].compiled_source.artifact, 'logic')
    const group = step[mode].materialized_group
    assert.deepEqual(group, step.developer.materialized_group)
    assert.equal(group.script_role, role)
    assert.equal(group.script_hash, ledger.logic_script_hash)
    assert.equal(step[mode].assurance, mode === 'developer' ? 'compiled-source' : 'independent')
    assert.deepEqual(tx.cell_deps[group.code_cell_dep_index].out_point, {tx_hash: ledger.deployment, index: '0x0'})
  }
}

const rows = read('target/logic-dual-groups.jsonl').trim().split('\n').map(line => JSON.parse(line))
assert.equal(rows.length, 6)
for (const arm of ['original', 'cellscript']) {
  const run = receipt[arm]
  assert.equal(run.rejected.length, 12)
  assert.equal(run.units, receipt.original.units)
  for (const [name, role] of Object.entries(roles)) {
    if (!role) continue
    const matches = rows.filter(row => row.tx_hash === run[name].tx_hash)
    assert.equal(matches.length, 1)
    const [row] = matches
    assert.equal(row.elf_sha256, run.code_sha256[0])
    assert.equal(row.role, role)
    assert.equal(row.step, name)
    if (arm === 'cellscript') assert.equal(row.script_hash, ledger.logic_script_hash)
  }
}

// A second pair of chains has independent funding, keys and signatures.
// Compare the same Logic program groups only. Whole-transaction costs vary.
const repeat = json(`${lab}/repeat/signed-dual-data2.json`)
const rerun = read('target/logic-repeat-groups.jsonl').trim().split('\n').map(line => JSON.parse(line))
assert.equal(rerun.length, 6)
assert.deepEqual(repeat.network, receipt.network)
for (const arm of ['original', 'cellscript']) {
  const first = receipt[arm]
  const second = repeat[arm]
  assert.equal(second.rejected.length, 12)
  assert.equal(second.units, first.units)
  assert.notEqual(second.deployment.tx_hash, first.deployment.tx_hash)
  assert.notEqual(second.deployment.tx.outputs[2].lock.args, first.deployment.tx.outputs[2].lock.args)
  for (const [name, role] of Object.entries(roles)) {
    assert.notEqual(second[name].tx_hash, first[name].tx_hash)
    if (!role) continue
    const reference = rows.find(row => row.tx_hash === first[name].tx_hash)
    const matches = rerun.filter(row => row.tx_hash === second[name].tx_hash)
    assert.deepEqual(matches, [{...reference, tx_hash: second[name].tx_hash}])
  }
}
