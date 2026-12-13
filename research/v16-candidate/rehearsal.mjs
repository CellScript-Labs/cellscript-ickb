// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {checkFailures} from '../receipt-order/failures.mjs'

const [baseline, candidate, historical, rehearsal] = process.argv.slice(2)
const read = path => readFileSync(path, 'utf8').replaceAll('\r\n', '\n')
const before = JSON.parse(read(baseline))
const after = JSON.parse(read(candidate))
assert.equal(after.equivalence_status, 'NOT_PROVEN')
assert.equal(after.production_equivalence_claim, false)
assert.equal(after.equivalence_evidence.cellscript_source_commit, read(new URL('./rehearsal.rev', import.meta.url)).trim())
checkFailures(read(historical), before, after, 51)

const log = read(rehearsal)
const verdicts = [...log.matchAll(/^test result: .*$/gm)]
assert.equal(verdicts.length, 1)
assert.match(verdicts[0][0], /^test result: FAILED\. 222 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out;/)
const tests = text => [...text.matchAll(/^test (differential_\w+) \.\.\. (ok|FAILED)$/gm)]
const cases = tests(log)
const names = new Set(cases.map(m => m[1]))
assert.equal(names.size, 187)
assert.equal(cases.length, 187)
assert.deepEqual(names, new Set(tests(read(historical)).map(m => m[1])))
for (const [,name,result] of cases) assert.equal(result, 'ok', name)
const failed = [...log.matchAll(/^test (\w+) \.\.\. FAILED$/gm)].map(m => m[1]).sort()
assert.deepEqual(failed, [
  'ickb_claim_manifest_covers_declared_executable_branches',
  'ickb_diff_matrix_structure_and_model_rows_valid',
])
assert.ok(log.includes('production equivalence requires equivalence_status=PROVEN'))
assert.ok(log.includes('production equivalence requires production_equivalence_claim=true'))
assert.match(log, /left: String\("NOT_PROVEN"\)\s+right: "PROVEN"/)
console.log('Historical suite failed on 173 changed executables. Both claim checks rejected the candidate. All 187 differential cases matched it.')
