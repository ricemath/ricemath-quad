// Number-form contract: node --test wasm/tests/number_forms.mjs <module.wasm>.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';
import { load } from '../js/quad.js';

const root = new URL('../../', import.meta.url);
const table = readFileSync(new URL('docs/number-forms.tsv', root), 'utf8').trimEnd().split('\n');
const columns = table.shift().split('\t');
const rows = table.map(line => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const page = readFileSync(new URL('wasm/js/README.md', root), 'utf8');
const types = readFileSync(new URL('wasm/js/quad.d.ts', root), 'utf8');
const quad = await load(readFileSync(process.argv[2] ?? new URL('../../target/wasm/ricemath_quad_wasm.wasm', import.meta.url)));
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

test('Given table forms, when coverage runs, then each has a binding or a page reason', () => {
  for (const row of rows) {
    for (const [form, ending] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'Integer']]) {
      if (row[form] === '-') continue;
      const name = camel(row.function) + ending;
      if (typeof quad.f64[name] === 'function') {
        assert.match(types, new RegExp(`\\b${name}\\(`), name);
        assert.equal(typeof quad.f32[name], 'function', name);
      } else {
        assert.match(page, new RegExp(`\\| ${row.function} \\| [^|]*\\b${form}\\b[^|]* \\| [^|]+\\|`), name);
      }
    }
  }
});

test('Given no rounded ratio binding, when unsafe integers or fractions arrive, then no exactness is claimed', () => {
  assert.equal(rows.filter(row => row.ratio !== '-').every(row => row.module === 'batch'), true);
  assert.equal(Object.keys(quad.f64).some(name => name.endsWith('Ratio')), false);
  for (const input of [9007199254740993n, 1n << 63n, -(1n << 63n) - 1n, { num: 1n, den: 0n }]) {
    assert.throws(() => quad.f64.trapezoid([0, 1], input));
    assert.throws(() => quad.f64.trapezoidF32([0, 1], input));
  }
});

test('Given an f32 overflow, when a form is called, then it reports invalid input', () => {
  assert.throws(() => quad.f64.trapezoidF32([0, 1], Number.MAX_VALUE), { code: 3 });
});

test('Given suffix forms, when selected, then they use native f32 defaults and arithmetic', () => {
  for (const row of rows.filter(row => row.f32 !== '-')) {
    const base = camel(row.function);
    if (typeof quad.f64[base + 'F32'] !== 'function') continue;
    assert.equal(quad.f64[base + 'F32'], quad.f32[base], base);
  }
  const y = [1 + 2 ** -24, 2 + 2 ** -23, 3 + 2 ** -22];
  const saved = [...y];
  const dx = 1 + 2 ** -24;
  const rounded = y.map(Math.fround);
  const expected = Math.fround(Math.fround(Math.fround(rounded[0] + rounded[2]) / 2) + rounded[1]);
  assert.equal(quad.f64.trapezoidF32(y, dx), expected);
  assert.deepEqual(y, saved);
  const weights = quad.f64.weightsTrapezoidXF32([0, 1, 3]);
  assert.ok(weights instanceof Float32Array);
  const integrated = quad.f64.qagF32(x => x * x, 0, 1);
  assert.equal(integrated.value, Math.fround(integrated.value));
  assert.equal(integrated.abserr, Math.fround(integrated.abserr));
  assert.throws(() => quad.f64.gaussLegendreF32(() => Number.MAX_VALUE, 0, 1, 3), { code: 2 });
  assert.throws(() => quad.f64.trapezoidF32([0, Number.MAX_VALUE], 1), { code: 3 });
});

test('Given an unimplemented form request, when generation runs, then it refuses silent omission', () => {
  const script = `
import csv
import runpy
from pathlib import Path

g = runpy.run_path('tools/gen_wasm_number_forms.py')
with Path('docs/number-forms.tsv').open() as stream:
    row = next(r for r in csv.DictReader(stream, delimiter='\\t') if r['function'] == 'trapezoid')
template = Path('wasm/js/quad.d.ts.in').read_text()
for form in ('ratio', 'integer'):
    requested = {**row, form: 'rounded'}
    try:
        g['requested']([requested], template)
    except SystemExit as error:
        assert 'needs an implementation' in str(error), error
    else:
        raise AssertionError('silently omitted requested form: ' + form)
try:
    g['requested']([row], template.replace('  trapezoid(', '  removed('))
except SystemExit as error:
    assert 'missing plain binding' in str(error), error
else:
    raise AssertionError('accepted a removed binding')
`;
  execFileSync('python3', ['-I', '-c', script], { cwd: root, stdio: 'pipe' });
});

test('Given Rust-only uncertainty forms, when generation runs, then exclusions require page reasons', () => {
  const script = `
import csv
import runpy
from pathlib import Path
from unittest.mock import patch

g = runpy.run_path('tools/gen_wasm_number_forms.py')
with Path('docs/number-forms.tsv').open() as stream:
    rows = [r for r in csv.DictReader(stream, delimiter='\\t') if r['function'] in ('trapezoid_u', 'simpson_u')]
assert len(rows) == 2
template = Path('wasm/js/quad.d.ts.in').read_text()
page = Path('wasm/js/README.md').read_text()
for row in rows:
    assert row['f32'] == 'native'
    assert g['requested']([row], template) == []
    with patch.object(Path, 'read_text', return_value=page.replace('| ' + row['function'] + ' |', '| removed |')):
        try:
            g['requested']([row], template)
        except SystemExit as error:
            assert 'missing number-form reason' in str(error), error
        else:
            raise AssertionError('accepted an undocumented exclusion: ' + row['function'])
`;
  execFileSync('python3', ['-I', '-c', script], { cwd: root, stdio: 'pipe' });
});
