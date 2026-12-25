// Replay test of the Cauchy principal value of the wasm wrapper:
// node wasm/tests/principal_value.mjs <wasm path> (under 1 minute). It reads
// tests/fixtures/principal_value.tsv in place with the tolerance of tests/principal_value.rs,
// and tests invalid input and an error thrown in a callback.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, CODE, QuadError } from '../js/quad.js';

const root = new URL('../../', import.meta.url);
const text = await readFile(new URL('tests/fixtures/principal_value.tsv', root), 'utf8');
const table = text.split('\n').filter(line => line && !line.startsWith('#')).map(line => line.split('\t')).slice(1);
const num = s => (s === 'inf' ? Infinity : s === '-inf' ? -Infinity : Number(s));
const families = {
  const: () => 1, exp: Math.exp, lorentz: x => 1 / (1 + x * x),
};
assert.equal(process.argv.length, 3, 'usage: node wasm/tests/principal_value.mjs <wasm path>');
const quad = await load(await readFile(process.argv[2]));
const q = quad.f64;
let valid = 0, invalid = 0;
for (const [routine, kind, n, a, b, c, o, epsabs, epsrel, expect] of table) {
  const f = kind === 'pow' ? x => x ** Number(n) : (families[kind] ?? families.lorentz);
  const options = { epsabs: num(epsabs), epsrel: num(epsrel), limit: 200 };
  const call = () => (routine === 'cpv' ? q.cauchyPv(f, num(a), num(b), num(c), options) : q.cauchyPvInfinite(f, num(c), options));
  if (expect === 'invalid') {
    assert.throws(call, error => error instanceof QuadError && error.code === CODE.INVALID_INPUT, `${routine} ${a} ${b} ${c}`);
    invalid++;
    continue;
  }
  const r = call(), want = num(o), err = Math.abs(r.value - want);
  const tol = Math.max(options.epsabs, options.epsrel * Math.abs(want));
  assert.equal(r.status, 'converged', `${routine} ${kind} ${n} ${a} ${b} ${c}`);
  assert.ok(err <= 4 * tol + 1e-12 * Math.max(1, Math.abs(want)), `${routine} ${kind} ${c}: ${r.value} vs ${want}`);
  assert.ok(r.abserr >= err && r.evaluations > 0, `${routine} ${kind} ${c}: abserr`);
  valid++;
}
assert.ok(valid >= 30, `${valid} valid rows`);
assert.equal(invalid, 5);
// Invalid input: the integrand is not called.
const never = () => { throw new Error('integrand called'); };
for (const call of [() => q.cauchyPv(never, 0, 1, 0), () => q.cauchyPv(never, 1, 0, 0.5), () => q.cauchyPv(never, 0, 1, NaN),
  () => q.cauchyPvInfinite(never, Infinity)]) {
  assert.throws(call, error => error instanceof QuadError && error.code === CODE.INVALID_INPUT);
}
// An error thrown in a callback reaches the caller and the module stays usable.
assert.throws(() => q.cauchyPv(() => { throw new RangeError('boom'); }, 0, 1, 0.5), error => error instanceof RangeError && error.message === 'boom');
assert.throws(() => q.cauchyPvInfinite(() => { throw new RangeError('boom'); }, 0), error => error instanceof RangeError);
assert.ok(Math.abs(q.cauchyPv(() => 1, 0, 4, 1).value - Math.log(3)) < 1e-8);
assert.ok(Math.abs(quad.f32.cauchyPv(() => 1, 0, 1, 0.25).value - Math.log(3)) < 1e-3);
console.log(`principal value replay: ${valid} valid rows, ${invalid} invalid rows`);
