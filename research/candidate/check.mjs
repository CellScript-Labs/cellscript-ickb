// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const [mode, compiler, runner, log, candidate] = process.argv.slice(2)
assert.ok(['clean', 'dirty', 'archive'].includes(mode))
const read = file => readFileSync(file, 'utf8')
const json = file => JSON.parse(read(file))
const digest = bytes => '0x' + createHash('sha256').update(bytes).digest('hex')
const hash = file => digest(readFileSync(file))
const source = mode === 'clean' ? read(new URL('./compiler.rev', import.meta.url)).trim() : null
const benchmark = mode === 'archive' ? null : '9120a799eec0636f863fc11617a6e5f37bae1505'
const baseline = join(compiler, 'tests/benchmarks/ickb_diff')
const inputs = {
  cellscript_source_commit: source,
  benchmark_commit: benchmark,
  baseline_matrix_sha256: hash(join(baseline, 'matrix.json')),
  claim_manifest_sha256: hash(join(baseline, 'claim_manifest.json')),
  cargo_lock_sha256: hash(join(compiler, 'Cargo.lock')),
}
assert.equal(inputs.baseline_matrix_sha256, '0x6cecc82e4ccaa9de955c60be9243cbd696ecf60551209d81df1ce2668f8bb409')
assert.equal(inputs.claim_manifest_sha256, '0x034bc6b427522245c9fdbbe900ee1cd40ad23bb77e8eee88c9c1cfc6abbef305')
const matrix = join(candidate, 'matrix.json')
assert.deepEqual(json(join(candidate, 'provenance.json')), {
  schema: 'cellscript-ickb-candidate-provenance-v1',
  inputs,
  runner_sha256: hash(runner),
  candidate_matrix_sha256: hash(matrix),
})
const x = json(matrix)
assert.equal(x.equivalence_evidence.cellscript_source_commit, source)
assert.equal(x.equivalence_status, 'NOT_PROVEN')
assert.equal(x.production_equivalence_claim, false)
assert.equal(x.mode, 'EXECUTED_CKB_VM_DIFF')
assert.equal(x.rows.length, 187)
assert.equal(new Set(x.rows.map(r => r.scenario)).size, 187)
const counts = { pass: 0, fail: 0 }
for (const { execution: e } of x.rows) {
  assert.equal(e.statuses_match, true)
  assert.equal(e.cellscript_status, e.original_ickb_status)
  counts[e.cellscript_status]++
  const context = e.transaction_context_sha256
  assert.deepEqual(Object.keys(context).sort(), ['cellscript', 'original'])
  for (const h of Object.values(context)) assert.match(h, /^0x[0-9a-f]{64}$/)
  // Only the cross-run comparison excludes randomized context digests.
  delete e.transaction_context_sha256
}
assert.deepEqual(counts, { pass: 37, fail: 150 })
const stable = digest(JSON.stringify(x.rows))
assert.equal(stable, '0x4e05bb3059586f786811e54c11aa7478bd7c094250db862e11b8d8667809ca78')
const reference = json(new URL('../receipt-order/report.json', import.meta.url))
// Compare the rest of the envelope to the previous study in memory only.
const prior = structuredClone(x)
prior.equivalence_evidence.cellscript_source_commit =
  json(join(baseline, 'matrix.json')).equivalence_evidence.cellscript_source_commit
assert.equal(digest(JSON.stringify(prior)), '0x' + reference.candidate_stable_sha256)
const groups = read(log).split('\n').filter(line => line.includes('wrong-owner group: '))
  .map(line => JSON.parse(line.split('wrong-owner group: ')[1]))
const sorted = records => records.map(record => JSON.stringify(record)).sort()
assert.equal(groups.length, 4)
assert.deepEqual(sorted(groups), sorted(reference.current.flatMap(r => [r.receipt, r.token])))
console.log(JSON.stringify({ mode, source, benchmark, counts, stable, groups: groups.length }))
