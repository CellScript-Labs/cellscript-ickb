// SPDX-License-Identifier: MIT
// Restore four canonical WitnessArgs values without redistributing Bitcoin proofs.
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {readFileSync,writeFileSync} from 'node:fs'
const sha=bytes=>createHash('sha256').update(bytes).digest('hex')
const raw=readFileSync(process.argv[2])
assert.equal(sha(raw),'c692febba24db537452a9b6e8f87a671436752662a9b05477846f719ba4c90b5')
const proofs=JSON.parse(raw)
const rows=JSON.parse(readFileSync(new URL('inputs.json',import.meta.url)))
let restored=0
for(const row of rows){
  for(const [i,slot] of row.slots.entries()){
    if(slot.value!==null)continue
    assert.equal(i,1)
    assert.equal(row.slug,'rgbpp')
    assert(row.source.endsWith('/released'))
    assert.equal(slot.field,'WitnessArgs')
    const proof=Buffer.from(proofs[slot.fixture].proof.replace(/^0x/,''),'hex')
    const n=proof.length
    const header=Buffer.alloc(32)
    const offsets=[32+n,16,32+n,32+n,12+n,12+n,8,n]
    offsets.forEach((v,j)=>header.writeUInt32LE(v,j*4))
    const bytes=Buffer.concat([header,proof])
    assert.equal('0x'+sha(bytes),slot.unlock_sha256)
    slot.value='0x'+bytes.toString('hex')
    delete slot.fixture
    delete slot.unlock_sha256
    restored++
  }
}
assert.equal(restored,4)
writeFileSync(process.argv[3],JSON.stringify(rows,null,2)+'\n')
