// SPDX-License-Identifier: MIT
// Confirm the generated ABI, exact signed slots and the proof inventory in both profiles.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'

const read = path => readFileSync(path, 'utf8')
const json = path => JSON.parse(read(path))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const source = sha(readFileSync('src/logic.cell'))
const upstream = json('docs/logic-upstream.json')
assert.equal(source, upstream.source_sha256)
const deployed = upstream.variants.default.deployment
const publicElf = readFileSync('target/artifacts/logic.elf')
const original = json('target/artifacts/logic.elf.meta.json')
assert.equal(sha(publicElf), deployed.elf_sha256)
assert.equal(original.artifact_hash, deployed.ckb_data_hash)
assert.deepEqual(original.actions[0].effects, upstream.effects)

function inventory(metadata) {
  const plan = metadata.runtime.proof_plan
  const projected = new Set()
  const selectors = []
  for (const record of plan) {
    assert.ok(record.on_chain_checked && record.status === 'ckb-runtime' && record.codegen_coverage_status === 'covered')
    const { origin, scope, coverage, reads, ...rest } = record
    projected.add(JSON.stringify(rest))
    if (record.feature.startsWith('source-')) selectors.push([origin, record.feature])
  }
  return {schema: metadata.metadata_schema_version, records: plan.length, projected: projected.size, selectors}
}
const baseline = inventory(original)
assert.equal(baseline.records, upstream.variants.default.proof.record_count)
assert.equal(baseline.projected, upstream.variants.default.proof.capability_count)

let comparison
for (const trial of ['logic', 'withdrawal', 'withdrawal-data2']) {
  const base = `target/logic-review-${trial}`
  const saved = json(`docs/signed-${trial}.json`).cellscript
  const ledger = json(`${base}/evidence.json`)
  const data2 = trial === 'withdrawal-data2'
  assert.deepEqual(readFileSync(`${base}/receipt.elf`), publicElf)
  assert.equal(ledger.public_compiler, upstream.compiler)
  assert.equal(ledger.logic_source_sha256, '0x' + source)
  assert.equal(ledger.logic_elf_sha256, '0x' + deployed.elf_sha256)
  assert.equal(ledger.logic_hash_type, data2 ? 'data2' : 'data1')
  assert.equal(ledger.logic_script_hash !== '0x' + deployed.logic_script_hash, data2)
  assert.equal(ledger.token_script_hash !== '0x' + deployed.xudt_script_hash, data2)
  assert.equal(saved.mint.tx.outputs[0].type.hash_type, 'data1')
  assert.equal(saved.mint.tx.outputs[0].type.args, ledger.logic_script_hash + '00000080')
  assert.deepEqual(ledger.effects, upstream.effects)
  assert.ok(!ledger.effects.context_reads.some(read => read.access === 'witness'))
  const independent = json(`${base}/metadata.json`)
  const ordinary = json(`${base}/ordinary.json`)
  assert.deepEqual(independent.runtime.proof_plan, ordinary.runtime.proof_plan)
  const facts = inventory(ordinary)
  assert.equal(facts.records, ledger.proof_records)
  assert.deepEqual(facts, comparison ?? facts)
  comparison = facts
  for (const mode of ['developer', 'architect']) {
    const sdk = await import(`../../${base}/${mode}-sdk/src/index.ts`)
    assert.deepEqual(sdk.entryWitnessContracts.entries, [{kind: 'action', name: 'verify', params: []}])
    assert.equal(sdk.encodeEntryWitness('action', 'verify', []).length, 0)
    assert.throws(() => sdk.encodeEntryWitness('lock', 'verify', []), /no declared entry/)
    for (const step of ledger.steps) {
      const name = step.step
      const manifest = json(`${base}/${name}-${mode}.json`)
      const slots = manifest.transaction.witnesses
      const tx = saved[name].tx
      assert.equal(slots.length, tx.witnesses.length)
      for (const [i, slot] of slots.entries()) {
        if (name === 'withdrawal' && i === 0) {
          assert.equal(slot.raw.bytes, '0x')
          assert.equal(tx.witnesses[i], '0x')
        } else {
          const raw = Buffer.from(tx.witnesses[i].slice(2), 'hex')
          assert.equal(raw.length, 85)
          assert.deepEqual(Object.keys(slot).sort(), ['lock', 'lock_bytes'])
          assert.equal(slot.lock_bytes, '0x' + raw.subarray(20).toString('hex'))
        }
      }
      const accepted = data2 && ['deposit', 'mint'].includes(name)
      assert.equal(step[mode].admitted, accepted)
      if (accepted) {
        const group = step[mode].materialized_group
        assert.equal(group.script_role, 'type')
        assert.equal(group.script_hash, ledger.logic_script_hash)
        assert.equal(step[mode].assurance, mode === 'developer' ? 'compiled-source' : 'independent')
        assert.deepEqual(tx.cell_deps[group.code_cell_dep_index].out_point, {tx_hash: ledger.deployment, index: '0x0'})
      }
    }
  }
}
writeFileSync('target/logic-proof.json', JSON.stringify({baseline, comparison}, null, 2) + '\n')
