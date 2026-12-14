// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'

// Preserve all 64 bits of packed since values through JSON serialization.
const exact = (key, value, context) => typeof value === 'number' && !Number.isSafeInteger(value)
  ? JSON.rawJSON(context.source)
  : value
const read = path => JSON.parse(readFileSync(path), exact)
const matrix = read(process.argv[2])
const benchmark = read('tests/benchmarks/ickb_diff/matrix.json')
const expected = read('docs/differential.json')
const pin = readFileSync('compiler.rev', 'utf8').trim()
assert.equal(expected.compiler, pin)
assert.equal(matrix.equivalence_evidence.cellscript_source_commit, pin)
for (const evidence of [matrix, expected]) {
  assert.equal(evidence.equivalence_status, 'NOT_PROVEN')
  assert.equal(evidence.production_equivalence_claim, false)
}
const names = rows => rows.map(row => row.scenario).sort()
const keys = Object.keys(expected.scenarios).sort()
assert.equal(keys.length, 187)
assert.deepEqual(names(matrix.rows), keys)
assert.deepEqual(names(benchmark.rows), keys)
for (const {scenario, execution, ...labels} of matrix.rows) {
  const original = benchmark.rows.find(row => row.scenario === scenario)
  const {execution: reference, scenario: name, ...pinned} = original
  assert.deepEqual(labels, pinned, name)
  const {transaction_context_sha256: context, ...stable} = execution
  assert.deepEqual(Object.keys(context).sort(), ['cellscript', 'original'])
  assert.equal(stable.original_ickb_status, reference.original_ickb_status, scenario)
  assert.equal(stable.cellscript_status, reference.cellscript_status, scenario)
  assert.equal(stable.original_ickb_status, stable.cellscript_status, scenario)
  const row = expected.scenarios[scenario]
  assert.equal(row.status, stable.cellscript_status)
  assert.equal(row.original_exit, stable.original_ickb_exit_code)
  assert.equal(row.translated_exit, stable.cellscript_exit_code)
  assert.equal(row.original_cycles, stable.original_cycles)
  assert.equal(row.translated_cycles, stable.cellscript_cycles)
  const digest = createHash('sha256').update(JSON.stringify(stable)).digest('hex')
  assert.equal(digest, row.execution_sha256, scenario)
}
console.log('187 stable VM execution records matched')
