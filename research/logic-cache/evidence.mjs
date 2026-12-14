// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

export const study = dirname(fileURLToPath(import.meta.url));
export const root = resolve(study, '../..');
export const arms = JSON.parse(readFileSync(resolve(study, 'arms.json')));
export const hash = data => createHash('sha256').update(data).digest('hex');
const suites = {logic: 136, 'logic-edges': 11, 'logic-dao': 2};

// Every non-selected arm differs from docs/ in only these measured fields.
// The hash covers the entire original JSON, including the unchanged fields.
function expand(rows, arm, deltas) {
  assert.equal(rows.length, deltas.length);
  rows.forEach((row, i) => {
    const [group_cycles, tx, stack_bytes = arm.stack_bytes,
      touched_bytes = arm.touched_bytes, script_hash = arm.script_hash] = deltas[i];
    const {elf_bytes, elf_sha256} = arm;
    const group = row.cellscript.logic ?? row.cellscript;
    Object.assign(group, {elf_sha256, group_cycles, stack_bytes, touched_bytes});
    if (row.cellscript.logic) {
      row.cellscript.transaction_cycles = tx;
    } else {
      const code_cell_shannons = (elf_bytes + 61) * 100_000_000;
      Object.assign(group, {elf_bytes, code_cell_shannons, script_hash});
      if (row.type_group) row.type_group.cellscript = group;
      row.transaction_cycles.cellscript = tx;
    }
  });
}

export function snapshots(name) {
  const arm = arms[name];
  const docs = name === 'claims-no-inline' ? 'research/baseline/docs/logic-no-inline' : 'research/baseline/docs';
  const result = {};
  const fixtures = new Set();
  for (const [key, count] of Object.entries(suites)) {
    const file = key + '.json';
    const rows = JSON.parse(readFileSync(resolve(root, docs, file)));
    assert.equal(rows.length, count);
    if (arm.deltas) expand(rows, arm, arm.deltas[key]);
    for (const row of rows) {
      fixtures.add(row.fixture_sha256);
      const group = row.cellscript.logic ?? row.cellscript;
      assert.equal(group.elf_sha256, arm.elf_sha256);
      assert.equal(group.exit === 0, (row.upstream.logic ?? row.upstream).exit === 0);
    }
    const bytes = JSON.stringify(rows, null, 2) + '\n';
    assert.equal(hash(bytes), arm.snapshots_sha256[key], name + ' ' + file);
    result[file] = bytes;
  }
  assert.equal(fixtures.size, 149);
  return result;
}

function summary(data, side) {
  const groups = file => JSON.parse(data[file]).map(row => row[side]);
  const main = groups('logic.json');
  const edges = groups('logic-edges.json');
  const total = rows => rows.reduce((sum, g) => sum + g.group_cycles, 0);
  return {
    elf: main[0].elf_bytes,
    stack: Math.max(...main.map(g => g.stack_bytes)),
    touched: Math.max(...main.map(g => g.touched_bytes)),
    main: total(main), edges: total(edges)
  };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const table = {Rust: summary(snapshots('claims-default'), 'upstream')};
  for (const name of Object.keys(arms)) table[name] = summary(snapshots(name), 'cellscript');
  console.table(table);
}
