// README test of @ricemath/quad: node --test wasm/tests/readme.mjs (under 1 minute).
// Builds with wasm/build-npm.sh, copies the package files into a temporary node_modules,
// runs every example block of wasm/js/README.md and compares its output with the text block
// after it. Also checks the function sections, the section order and the links.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const text = readFileSync(join(jsDir, 'README.md'), 'utf8');
const lines = text.split('\n');
const tmp = mkdtempSync(join(tmpdir(), 'ricemath-quad-readme-'));
let app = '';

before(() => {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: ['ignore', 'ignore', 'inherit'] });
  app = join(tmp, 'app');
  const target = join(app, 'node_modules', '@ricemath', 'quad');
  mkdirSync(target, { recursive: true });
  const pkg = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));
  for (const file of ['package.json', ...pkg.files]) cpSync(join(jsDir, file), join(target, file));
});
after(() => rmSync(tmp, { recursive: true, force: true }));

/** Every js block that a text block follows: the code and the output that the page shows. */
function exampleBlocks() {
  const blocks = [];
  for (let i = 0; i < lines.length; i += 1) {
    if (lines[i] !== '```js') continue;
    const close = lines.indexOf('```', i + 1);
    let next = close + 1;
    while (lines[next] === '') next += 1;
    if (lines[next] !== '```text') continue;
    const end = lines.indexOf('```', next + 1);
    blocks.push({ code: lines.slice(i + 1, close), shown: lines.slice(next + 1, end), line: i + 1 });
  }
  return blocks;
}

test('every example block prints the output that the block after it shows', () => {
  const blocks = exampleBlocks();
  assert.ok(blocks.length >= 19, `only ${blocks.length} example blocks`);
  for (const { code, shown, line } of blocks) {
    const script = join(app, 'example.mjs');
    writeFileSync(script, code.join('\n') + '\n');
    const out = execFileSync(process.execPath, [script], { cwd: app, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), shown, `block at line ${line}`);
  }
});

test('each function of the package has a section with the fixed labels', () => {
  const names = ['qag', 'qags', 'qagi', 'tanhSinh', 'expSinh', 'sinhSinh', 'romberg', 'adaptiveSimpson',
    'gaussLegendre', 'gaussKronrod', 'trapezoid', 'trapezoidX', 'simpson', 'epsilonLimit', 'oouraSin', 'oouraCos', 'filonSin', 'filonCos', 'cauchyPv', 'cauchyPvInfinite', 'cubature', 'defaults'];
  for (const name of names) {
    const at = lines.indexOf(`### \`${name}\``);
    assert.ok(at >= 0, `section ${name} missing`);
    const end = lines.findIndex((line, i) => i > at && line.startsWith('#'));
    const body = lines.slice(at, end < 0 ? lines.length : end).join('\n');
    for (const label of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
      assert.ok(body.includes(label), `${name} lacks ${label}`);
    }
  }
});

test('the sections are in the order of the task and every link is absolute or inside the page', () => {
  const order = ['# @ricemath/quad, for JavaScript and TypeScript', '## Install', '## Quick start',
    '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
  const found = lines.filter(line => /^#{1,2} /.test(line));
  assert.deepEqual(found, order);
  lines.forEach((line, i) => {
    for (const match of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(match[1].startsWith('https://') || match[1].startsWith('#'), `line ${i + 1}: link ${match[1]} is not absolute`);
    }
  });
  assert.ok(text.includes('https://github.com/ricemath/ricemath-quad/blob/main/docs/wasm.md'));
  assert.ok(text.includes('<!-- user-page -->'));
});

test('no line names ricemath-quad-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-quad-rust'), `line ${i + 1} names ricemath-quad-rust: ${line}`);
  });
});
