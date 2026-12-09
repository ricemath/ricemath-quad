// README test of @ricemath/quad: node --test wasm/tests/readme.mjs (under 1 minute).
// Builds with wasm/build-npm.sh, copies the package files into a temporary node_modules,
// runs the first "Example (Node)" code block of wasm/js/README.md and compares its output
// with the expected output in the comments. Also checks the section order and the links.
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

/** The code of the first js block under a heading. */
function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `${heading} missing`);
  const open = lines.findIndex((line, i) => i > start && line === '```js');
  assert.ok(open > start, `no js block under ${heading}`);
  const close = lines.findIndex((line, i) => i > open && line === '```');
  return lines.slice(open + 1, close);
}

test('the first Node example prints the output that its comments give', () => {
  const code = firstBlock('## Example (Node)');
  const expected = [];
  for (let i = 0; i < code.length; i += 1) {
    if (!code[i].startsWith('console.log(')) continue;
    assert.ok(code[i + 1]?.startsWith('// '), `line ${code[i]} has no expected output comment`);
    expected.push(code[i + 1].slice(3));
  }
  assert.ok(expected.length >= 2, 'the example needs at least two printed lines');
  const script = join(app, 'example.mjs');
  writeFileSync(script, code.join('\n') + '\n');
  const out = execFileSync(process.execPath, [script], { cwd: app, encoding: 'utf8' });
  assert.deepEqual(out.trimEnd().split('\n'), expected);
});

test('the sections are in the order of the task and every link starts with https://', () => {
  const order = ['# @ricemath/quad', '## Install', '## Example (Node)', '## Example (browser)',
    '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
  const found = lines.filter(line => /^#{1,2} /.test(line));
  assert.deepEqual(found, order);
  lines.forEach((line, i) => {
    for (const match of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(match[1].startsWith('https://'), `line ${i + 1}: link ${match[1]} does not start with https://`);
    }
    for (const match of line.matchAll(/<(?:a|img)\b[^>]*(?:href|src)="([^"]*)"/g)) {
      assert.ok(match[1].startsWith('https://'), `line ${i + 1}: link ${match[1]} does not start with https://`);
    }
  });
  assert.ok(text.includes('https://github.com/ricemath/ricemath-quad/blob/HEAD/docs/wasm.md'));
});

test('no line names ricemath-quad-rust', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-quad-rust'), `line ${i + 1} names ricemath-quad-rust: ${line}`);
  });
});
