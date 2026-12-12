// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {
  appendFileSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync,
  rmSync, symlinkSync, writeFileSync
} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname, join} from 'node:path';
import {arms, hash, root, snapshots, study} from './evidence.mjs';

const compiler = '1f465296582894c0269e890a6fd05c8f9fc1e1b8';
const upstream = '567e95c96883b3daa69ba6ad41f89b4df4f1cd46';
const pins = {
  '.deps/cellscript': compiler,
  '.deps/ckb-sdk-rust': '1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce',
  'tests/benchmarks': '9120a799eec0636f863fc11617a6e5f37bae1505'
};
// Patch from the selected source back through each earlier implementation.
const steps = [
  ['claims-default', 'claims-no-inline'],
  ['cached', 'cached-no-inline'],
  ['ordered'],
  ['default', 'no-inline']
];
assert.deepEqual(steps.flat().sort(), Object.keys(arms).sort());
const work = mkdtempSync(join(tmpdir(), 'logic-cache-'));
const env = {...process.env, CARGO_BUILD_JOBS: '4', CARGO_PROFILE_DEV_DEBUG: '0',
  CARGO_TARGET_DIR: join(work, 'target')};
delete env.ICKB_LOGIC_NO_INLINE_ELF;
function run(command, ...args) {
  return execFileSync(command, args, {cwd: work, env, encoding: 'utf8',
    timeout: 15 * 60 * 1000, stdio: ['ignore', 'pipe', 'inherit']});
}

function prepare() {
  for (const [path, rev] of Object.entries(pins)) {
    const input = realpathSync(join(root, path));
    assert.equal(run('git', '-C', input, 'rev-parse', 'HEAD').trim(), rev);
    assert.equal(run('git', '-C', input, 'status', '--porcelain'), '', path + ' is dirty');
    mkdirSync(dirname(join(work, path)), {recursive: true});
    symlinkSync(input, join(work, path));
  }
  for (const file of ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'compiler.rev', 'upstream.rev',
    'src/logic.cell', 'examples/logic.rs', 'tests/logic.rs', 'tests/support/observation.rs',
    'tests/ickb_diff/deposit_vectors.tsv']) {
    mkdirSync(dirname(join(work, file)), {recursive: true});
    copyFileSync(join(root, file), join(work, file));
  }
  appendFileSync(join(work, 'tests/logic.rs'), '\n' + readFileSync(join(study, 'fallback.rs'), 'utf8'));
  assert.equal(readFileSync(join(work, 'compiler.rev'), 'utf8').trim(), compiler);
  assert.equal(readFileSync(join(work, 'upstream.rev'), 'utf8').trim(), upstream);
  run('cargo', 'build', '--quiet', '--locked', '--example', 'logic');
}

function measure(name, out) {
  const arm = arms[name];
  const profile = name.endsWith('no-inline') ? 'no-inline' : 'default';
  const elf = readFileSync(join(out, profile, 'build/debug/ickb_logic'));
  assert.equal(hash(elf), arm.elf_sha256);
  assert.equal(elf.length, arm.elf_bytes);
  const files = snapshots(name);
  mkdirSync(join(work, 'target/artifacts'), {recursive: true});
  mkdirSync(join(work, 'docs'), {recursive: true});
  writeFileSync(join(work, 'target/artifacts/logic.elf'), elf);
  for (const [file, bytes] of Object.entries(files)) {
    writeFileSync(join(work, 'docs', file), bytes);
    rmSync(join(work, 'target', file), {force: true});
  }
  rmSync(join(work, 'target/fallback.json'), {force: true});
  const filter = arm.fallback ? [] : ['--skip', 'receipt_fallback'];
  const output = run('cargo', 'test', '--quiet', '--locked', '--test', 'logic',
    '--', '--test-threads=1', ...filter);
  assert.ok(output.includes('test result: ok. ' + (arm.fallback ? 4 : 3) + ' passed;'), output);
  for (const [key, sha] of Object.entries(arm.snapshots_sha256)) {
    assert.equal(hash(readFileSync(join(work, 'target', key + '.json'))), sha);
  }
  if (arm.fallback) {
    assert.deepEqual(JSON.parse(readFileSync(join(work, 'target/fallback.json'))), arm.fallback);
  }
  console.log(name + ' verified 136 + 11 + 2 rows' + (arm.fallback ? ' and 2 isolated fallback cases' : ''));
}

try {
  console.log('Building the pinned compiler and Logic harness in a temporary directory');
  prepare();
  for (const step of steps) {
    const [source] = step;
    if (source !== 'claims-default') {
      run('patch', '--batch', '--forward', '--fuzz=0', '-p1', '-i', join(study, source + '.patch'));
    }
    const digest = hash(readFileSync(join(work, 'src/logic.cell')));
    for (const name of step) assert.equal(digest, arms[name].source_sha256);
    const out = join(work, 'builds', source);
    run('cargo', 'run', '--quiet', '--locked', '--example', 'logic', '--', out);
    const built = JSON.parse(readFileSync(join(out, 'build.json')));
    assert.equal(built.source_sha256, digest);
    assert.equal(built.compiler, compiler);
    assert.equal(built.upstream, upstream);
    for (const name of step) measure(name, out);
  }
} finally {
  rmSync(work, {force: true, recursive: true});
}
