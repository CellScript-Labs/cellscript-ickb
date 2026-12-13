// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'

export function checkFailures(contents, before, after, passed) {
  const log = contents.replaceAll('\r\n', '\n')
  const failures = [...log.matchAll(/^test result: FAILED\..*$/gm)]
  assert.equal(failures.length, 1)
  assert.ok(failures[0][0].startsWith(`test result: FAILED. ${passed} passed; 173 failed; 1 ignored;`))
  assert.equal(before.rows.length, 187)
  assert.equal(after.rows.length, 187)
  const expected = new Map()
  for (const [i, row] of before.rows.entries()) {
    assert.equal(row.scenario, after.rows[i].scenario)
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
}
