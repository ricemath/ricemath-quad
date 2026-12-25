// Replay test of the oscillating and cubature functions of the wasm wrapper:
// node wasm/tests/oscillating.mjs <wasm path> (under 1 minute). It reads tests/fixtures/oscillatory.tsv
// and tests/fixtures/cubature.tsv in place, uses the 1e-8 tolerance of the Go and Rust tests,
// and tests invalid input and an error thrown in a callback.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, CODE, QuadError } from '../js/quad.js';

const root = new URL('../../', import.meta.url);
/** @param {string} name */
async function rows(name) {
  const text = await readFile(new URL('tests/fixtures/' + name, root), 'utf8');
  return text.split('\n').filter(line => line && !line.startsWith('#')).map(line => line.split('\t')).slice(1);
}
const num = s => (s === 'inf' ? Infinity : Number(s));
const families = {
  inv_x: x => 1 / x, inv_sqrt_x: x => 1 / Math.sqrt(x), rational: x => 1 / (1 + x * x), poly_x: x => x,
  poly_quartic: x => 1 - 2 * x + 3 * x * x + 0.5 * x ** 4, exp: Math.exp,
};
assert.equal(process.argv.length, 3, 'usage: node wasm/tests/oscillating.mjs <wasm path>');
const quad = await load(await readFile(process.argv[2]));
const q = quad.f64;
const options = { epsabs: 1e-11, epsrel: 1e-11, maxEvaluations: 200000 };
const counts = {};
for (const [family, kind, w, a, b, o] of await rows('oscillatory.tsv')) {
  const f = families[family];
  assert.ok(f, `unknown family ${family}`);
  const want = num(o), lower = num(a), upper = num(b), omega = num(w);
  let name, r;
  if (upper === Infinity) {
    name = 'ooura_' + kind;
    r = (kind === 'sin' ? q.oouraSin : q.oouraCos)(f, omega, options);
  } else {
    name = 'filon_' + kind;
    r = (kind === 'sin' ? q.filonSin : q.filonCos)(f, lower, upper, omega, options);
  }
  counts[name] = (counts[name] ?? 0) + 1;
  assert.equal(r.status, 'converged', `${name} ${family} w=${w}`);
  assert.ok(Math.abs(r.value - want) <= 1e-8 * Math.max(1, Math.abs(want)), `${name} ${family} w=${w}: ${r.value} vs ${want}`);
}
for (const [name, least] of Object.entries({ ooura_sin: 14, ooura_cos: 7, filon_sin: 20, filon_cos: 25 })) {
  assert.ok(counts[name] >= least, `${name}: ${counts[name]} rows`);
}
let cubatureRows = 0;
for (const [key, n, o] of await rows('cubature.tsv')) {
  const dim = Number(n), want = num(o);
  if (key.startsWith('mono_')) {
    const e = key.slice(5).split('_').map(Number);
    const r = q.cubature(x => e.reduce((v, p, i) => v * x[i] ** p, 1), Array(dim).fill(0), Array(dim).fill(1));
    assert.ok(Math.abs(r.value - want) <= 1e-13, `${key}: ${r.value} vs ${want}`);
    cubatureRows++;
  }
}
assert.ok(cubatureRows >= 8, `${cubatureRows} cubature rows`);
// Triangle and tetrahedron rules against the monomial and exponential rows (tolerance of the Rust test).
const unitTri = [0, 0, 1, 0, 0, 1], tri = [0, 0, 2, 0, 1, 3];
const unitTet = [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1];
let simplexRows = 0;
for (const [key, n, o] of await rows('cubature.tsv')) {
  const want = num(o);
  if (key.startsWith('trimono_')) {
    const e = key.slice(8).split('_').map(Number);
    const f = x => x[0] ** e[0] * x[1] ** e[1];
    assert.ok(Math.abs(q.triangleGauss(f, unitTri, 4) - want) < 1e-15, `${key} gauss`);
    if (e[0] + e[1] <= 2) assert.ok(Math.abs(q.triangleSym2(f, unitTri) - want) < 1e-15, `${key} sym2`);
    simplexRows++;
  } else if (key.startsWith('tetmono_')) {
    const e = key.slice(8).split('_').map(Number);
    const f = x => x[0] ** e[0] * x[1] ** e[1] * x[2] ** e[2];
    assert.ok(Math.abs(q.tetrahedronGauss(f, unitTet, 4) - want) < 1e-15, `${key} gauss`);
    if (e[0] + e[1] + e[2] <= 2) assert.ok(Math.abs(q.tetrahedronSym2(f, unitTet) - want) < 1e-15, `${key} sym2`);
    simplexRows++;
  } else if (key === 'tri_exp') {
    assert.ok(Math.abs(q.triangleGauss(x => Math.exp(0.3 * x[0] - 0.2 * x[1]), tri, 12) - want) < 1e-13);
    simplexRows++;
  } else if (key === 'tet_exp') {
    assert.ok(Math.abs(q.tetrahedronGauss(x => Math.exp(x[0] + x[1] + x[2]), unitTet, 12) - want) < 1e-13);
    simplexRows++;
  }
}
assert.ok(simplexRows >= 8, `${simplexRows} simplex rows`);
assert.ok(Math.abs(quad.f32.triangleSym2(x => x[0] + x[1], unitTri) - 1 / 3) < 1e-6);
const simplexNever = () => { throw new Error('integrand called'); };
for (const call of [() => q.triangleSym2(simplexNever, [0, 0, 1, 0, NaN, 1]),
  () => q.triangleGauss(simplexNever, unitTri, 21), () => q.tetrahedronGauss(simplexNever, unitTet, 0),
  () => q.tetrahedronSym2(simplexNever, [0, 0, 0, 1, 0, 0, 0, Infinity, 0, 0, 0, 1])]) {
  assert.throws(call, error => error instanceof QuadError && error.code === CODE.INVALID_INPUT);
}
assert.throws(() => q.triangleSym2(simplexNever, [0, 0, 1]), error => error instanceof QuadError);
// Both precisions agree with the exact value of a smooth product.
const r32 = quad.f32.cubature(x => x[0] * x[1], [0, 0], [1, 2]);
assert.ok(Math.abs(r32.value - 1) < 1e-5);
// Invalid input: the code is the C code and the integrand is not called.
const never = () => { throw new Error('integrand called'); };
for (const call of [() => q.oouraSin(never, 0), () => q.oouraCos(never, -1), () => q.filonSin(never, 0, Infinity, 1),
  () => q.cubature(never, [0], [1]), () => q.cubature(never, [0, 0], [1, NaN])]) {
  assert.throws(call, error => error instanceof QuadError && error.code === CODE.INVALID_INPUT);
}
assert.throws(() => q.cubature(never, [0, 0], [1]), error => error instanceof QuadError);
// An error thrown in a callback reaches the caller and the module stays usable.
for (const call of [() => q.oouraSin(() => { throw new RangeError('boom'); }, 1), () => q.cubature(() => { throw new RangeError('boom'); }, [0, 0], [1, 1])]) {
  assert.throws(call, error => error instanceof RangeError && error.message === 'boom');
}
assert.ok(Math.abs(q.cubature(x => x[0] + x[1], [0, 0], [1, 1]).value - 1) < 1e-12);
console.log(`oscillating replay: ${Object.values(counts).reduce((s, v) => s + v, 0)} oscillating rows, ${cubatureRows} cubature rows`);
