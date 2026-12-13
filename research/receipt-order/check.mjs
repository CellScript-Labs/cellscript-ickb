// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {isDeepStrictEqual as equal} from 'node:util'

const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const historical = readFileSync('036.json')
assert.equal(sha(historical), '6cecc82e4ccaa9de955c60be9243cbd696ecf60551209d81df1ce2668f8bb409')
const before = JSON.parse(historical)
const after = JSON.parse(readFileSync('groups.json'))
assert.equal(after.equivalence_status, 'NOT_PROVEN')
assert.equal(after.production_equivalence_claim, false)
assert.equal(before.rows.length, 187)
assert.equal(after.rows.length, 187)
const changes = {}
const location = value => value?.replace(/by-(type|data)-hash\/[a-f0-9]{64}/g, 'by-$1-hash/<deployment>')
const stable = ['cellscript_status', 'original_ickb_status', 'original_ickb_exit_code', 'original_cycles',
  'original_ickb_binary_sha256', 'failure_mode', 'fee_shannons', 'occupied_capacity_shannons',
  'tx_size_bytes', 'tx_size_bytes_by_side', 'statuses_match']
for (const [i, row] of after.rows.entries()) {
  const prior = before.rows[i]
  const {execution: x, ...previous} = prior
  const {execution: y, ...current} = row
  assert.deepEqual(previous, current)
  assert.equal(y.statuses_match, true)
  for (const k of stable) assert.deepEqual(x[k], y[k], k)
  assert.deepEqual(Object.keys(x).sort(), Object.keys(y).sort())
  for (const k of Object.keys(x)) {
    if (k !== 'transaction_context_sha256' && !equal(x[k], y[k])) changes[k] = (changes[k] ?? 0) + 1
  }
  if (x.cellscript_cycles !== y.cellscript_cycles) assert.equal(y.cellscript_cycles - x.cellscript_cycles, -36)
  assert.equal(location(x.original_error), location(y.original_error))
  if (x.cellscript_exit_code === y.cellscript_exit_code) {
    assert.equal(location(x.cellscript_error), location(y.cellscript_error))
  } else {
    assert.ok(['wrong_xudt_binding','receipt_group_wrong_xudt_binding'].includes(x.failure_mode))
  }
  if (x.fixture_sha256 !== y.fixture_sha256) {
    assert.match(row.scenario, /owned-owner.*related/)
    const normalized = fixture => JSON.stringify(fixture, (key, value) =>
      /^(actual|expected)_(related_)?type_hash$/.test(key) ? '<deployment>' : value)
    assert.equal(normalized(x.normalized_fixture), normalized(y.normalized_fixture))
  }
  // Same two dynamic fields as execution_with_dynamic_context_hashes.
  for (const side of ['cellscript', 'original']) {
    assert.match(y.transaction_context_sha256[side], /^0x[0-9a-f]{64}$/)
    delete y.transaction_context_sha256[side]
  }
  assert.deepEqual(y.transaction_context_sha256, {})
  delete y.transaction_context_sha256
}
const digest = sha(JSON.stringify(after))
assert.equal(digest, '288acfeabe6f98301efc31920cea649163f90f9b49d613c1d61d3e0974f4a519')
function review(file, matrix) {
  const groups = readFileSync(file, 'utf8').split('\n')
    .filter(line => line.includes('wrong-owner group: '))
    .map(line => JSON.parse(line.split('wrong-owner group: ')[1]))
  assert.equal(groups.length, 4)
  const cases = []
  for (const mode of ['wrong_xudt_binding','receipt_group_wrong_xudt_binding']) {
    const inputs = mode === 'wrong_xudt_binding' ? [0] : [0,1]
    const row = matrix.rows.find(r => r.execution.failure_mode === mode).execution
    const index = groups.findIndex(g => equal(g.group.input_indices, inputs))
    assert.ok(index >= 0)
    const receipt = groups[index]
    const token = groups[index+1]
    assert.deepEqual(receipt.group.output_indices, [])
    assert.deepEqual(token.group.input_indices, [])
    assert.deepEqual(token.group.output_indices, [0])
    for (const [item, exit] of [[receipt, 48], [token, -52]]) {
      assert.equal(item.group.role, 'type')
      assert.match(item.group.script_hash, /^0x[0-9a-f]{64}$/)
      assert.equal(item.observation.exit_code, exit)
      assert.equal(item.observation.status, 'measured')
      assert.ok(item.observation.cycles > 0)
    }
    const first = receipt.group.script_hash < token.group.script_hash ? receipt : token
    assert.equal(row.cellscript_exit_code, first.observation.exit_code)
    assert.equal(row.original_ickb_exit_code, 11)
    cases.push({mode, first: row.cellscript_exit_code, receipt, token})
  }
  return cases
}
console.log(JSON.stringify({
  measured: after.rows.length, accepted: after.rows.filter(r=>r.execution.cellscript_status === 'pass').length,
  candidate_stable_sha256: digest, changes,
  previous: review('previous.log', before), current: review('current.log', after)
}, null, 2))

// Optional diagnosis of the pinned backend log. This never writes a benchmark
// or changes the result of the compiler gate.
if (process.env.ICKB_BACKEND_LOG) {
  const log = readFileSync(process.env.ICKB_BACKEND_LOG, 'utf8').replaceAll('\r\n', '\n')
  const failures = [...log.matchAll(/^test result: FAILED\..*$/gm)]
  assert.equal(failures.length, 1)
  assert.match(failures[0][0], /^test result: FAILED\. 49 passed; 173 failed; 1 ignored;/)
  const expected = new Map()
  for (const [i, row] of before.rows.entries()) {
    const a = row.execution.cellscript_artifact_sha256
    const b = after.rows[i].execution.cellscript_artifact_sha256
    if (a !== b) expected.set(row.scenario, [a, b])
  }
  assert.equal(expected.size, 173)
  const lines = log.split('\n')
  const observed = new Map()
  for (const [i, line] of lines.entries()) {
    const name = line.match(/failed: (.+) matrix execution object must match measured stable evidence$/)?.[1]
    if (!name) continue
    assert.ok(!observed.has(name), name)
    const hashes = ['left', 'right'].map((side, offset) => {
      const detail = lines[i + offset + 1].trimStart()
      assert.ok(detail.startsWith(side + ': Object '), name)
      return detail.match(/"cellscript_artifact_sha256": String\("(0x[a-f0-9]{64})"\)/)?.[1]
    })
    observed.set(name, hashes)
  }
  assert.deepEqual(observed, expected)
  console.error('Matched all 173 failed scenario names and both executable hashes. The backend gate remains failed.')
}
