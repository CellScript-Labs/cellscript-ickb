// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'
const read = path => JSON.parse(readFileSync(path,'utf8'))
const pin = name => readFileSync(new URL(name,import.meta.url),"utf8").trim()
const primary = pin("./compiler.rev")
const options = new Map([["--fixed-hash","./checker.rev"],["--rehearse","./rehearsal.rev"],["--checkpoint","./checkpoint.rev"]])
const args = process.argv.slice(4)
assert.ok(args.length === 0 || (args.length === 1 && options.has(args[0])))
const revision = args.length ? pin(options.get(args[0])) : primary
const hash = data => '0x'+createHash('sha256').update(data).digest('hex')
const [first,second] = process.argv.slice(2)
function observation(folder) {
  const source = read(join(folder,'provenance.json'))
  const file = join(folder,'matrix.json')
  assert.equal(source.candidate_matrix_sha256,hash(readFileSync(file)))
  assert.equal(source.inputs.cellscript_source_commit,revision)
  const matrix = read(file)
  assert.equal(matrix.equivalence_status,'NOT_PROVEN')
  assert.equal(matrix.production_equivalence_claim,false)
  const scenarios = matrix.rows.map(({scenario,execution})=>{
    const {transaction_context_sha256:context,...stable} = execution
    assert.deepEqual(Object.keys(context).sort(),['cellscript','original'])
    assert.equal(stable.cellscript_status,stable.original_ickb_status)
    return {scenario,status:stable.cellscript_status,execution_sha256:hash(JSON.stringify(stable))}
  })
  assert.equal(scenarios.length,187)
  assert.equal(new Set(scenarios.map(r=>r.scenario)).size,187)
  return {source,scenarios}
}
const a=observation(first)
const b=observation(second)
assert.deepEqual(a.scenarios,b.scenarios)
assert.deepEqual(a.source.inputs,b.source.inputs)
assert.equal(a.source.runner_sha256,b.source.runner_sha256)
const records={compiler:revision,equivalence_status:'NOT_PROVEN',production_equivalence_claim:false,scenarios:a.scenarios}
const archived = read(new URL("./records.json",import.meta.url))
assert.equal(archived.compiler,primary)
assert.deepEqual(records,{...archived,compiler:revision})
console.log('Both clean exports of the candidate matrix reproduce every reviewed execution field except per-run context hashes.')
