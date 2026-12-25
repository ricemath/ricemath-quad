// Page test of the C library: node capi/tests/readme.mjs (under 1 minute).
// Needs target/release/libricemath_quad_capi.a (the gate builds it first).
// Compiles and runs every c block of docs/c-api.md that a text block follows, and compares the
// printed output with the text block. Also checks the fixed labels of each function section.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const lines = readFileSync(join(root, 'docs', 'c-api.md'), 'utf8').split('\n');
const tmp = mkdtempSync(join(tmpdir(), 'ricemath-quad-capi-page-'));

/** Every c block that a text block follows: the program and the output that the page shows. */
function exampleBlocks() {
  const blocks = [];
  for (let i = 0; i < lines.length; i += 1) {
    if (lines[i] !== '```c') continue;
    const close = lines.indexOf('```', i + 1);
    let next = close + 1;
    while (lines[next] === '' || lines[next].startsWith('<!--')) next += 1;
    if (lines[next] !== '```text') continue;
    const end = lines.indexOf('```', next + 1);
    blocks.push({ code: lines.slice(i + 1, close), shown: lines.slice(next + 1, end), line: i + 1 });
  }
  return blocks;
}

try {
  const blocks = exampleBlocks();
  assert.ok(blocks.length >= 19, `only ${blocks.length} example blocks`);
  for (const { code, shown, line } of blocks) {
    const src = join(tmp, 'prog.c');
    const exe = join(tmp, 'prog');
    writeFileSync(src, code.join('\n') + '\n');
    execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-pedantic', '-I', join(root, 'capi', 'include'), src,
      join(root, 'target', 'release', 'libricemath_quad_capi.a'), '-ldl', '-lpthread', '-lm', '-o', exe],
    { stdio: ['ignore', 'ignore', 'inherit'] });
    const out = execFileSync(exe, { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), shown, `block at line ${line}`);
  }
  const names = ['qag', 'qags', 'qagp', 'qagi', 'tanh_sinh', 'exp_sinh', 'sinh_sinh', 'romberg',
    'adaptive_simpson', 'gauss_legendre', 'gauss_kronrod', 'trapezoid', 'trapezoid_x', 'simpson',
    'epsilon_limit', 'options_default', 'ooura_sin', 'ooura_cos', 'filon_sin', 'filon_cos', 'cubature',
    'triangle_sym2', 'tetrahedron_sym2', 'triangle_gauss', 'tetrahedron_gauss'];
  for (const name of names) {
    const at = lines.indexOf(`### \`${name}\``);
    assert.ok(at >= 0, `section ${name} missing`);
    const end = lines.findIndex((line, i) => i > at && line.startsWith('#') && !line.startsWith('#include'));
    const body = lines.slice(at, end < 0 ? lines.length : end).join('\n');
    for (const label of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
      assert.ok(body.includes(label), `${name} lacks ${label}`);
    }
  }
  console.log(`capi page: ok (${blocks.length} examples, ${names.length} functions)`);
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
