// Replay test of the sampled-data functions of the wasm wrapper:
// node wasm/tests/sampled.mjs <wasm path> (under 1 minute). It reads tests/data/sampled_cases.tsv in
// place, uses the 1e-13 tolerance of tests/sampled_data.rs, and tests invalid input and a stable result
// after a call that failed.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, CODE, QuadError } from '../js/quad.js';

assert.equal(process.argv.length, 3, 'usage: node wasm/tests/sampled.mjs <wasm path>');
const quad = await load(await readFile(process.argv[2]));
const q = quad.f64;
const text = await readFile(new URL('../../tests/data/sampled_cases.tsv', import.meta.url), 'utf8');
const rows = text.split('\n').filter(line => line && !line.startsWith('#')).map(line => line.split('\t'));
const list = s => s.split(',').map(Number);
const close = (got, want, scale, what) => assert.ok(Math.abs(got - want) <= 1e-13 * scale, `${what}: ${got} vs ${want}`);
const closeAll = (got, want, scale, what) => {
  assert.equal(got.length, want.length, what);
  got.forEach((g, i) => close(g, want[i], scale, `${what}[${i}]`));
};
const maxAbs = v => v.reduce((m, a) => Math.max(m, Math.abs(a)), 0);
const counts = { case: 0, peak: 0, between: 0 };
for (const r of rows) {
  counts[r[0]] = (counts[r[0]] ?? 0) + 1;
  if (r[0] === 'case') {
    const [, name, xs, ys, uys, uxs, covs, wts, cts, wss, ss, css, scale, tu, su, , commonU, xyu] = r;
    const x = list(xs), y = list(ys), uy = list(uys), ux = list(uxs);
    const sc = Number(scale);
    const wT = list(wts), wS = list(wss);
    closeAll(q.weightsTrapezoidX(x), wT, maxAbs(wT), name);
    closeAll(q.weightsSimpsonX(x), wS, maxAbs(wS), name);
    close(q.simpsonX(x, y), Number(ss), sc, name);
    closeAll(q.cumulativeTrapezoidX(x, y), list(cts), sc, name);
    closeAll(q.cumulativeSimpsonX(x, y), list(css), sc, name);
    close(q.trapezoidXU(x, y, uy).uncertainty, Number(tu), Number(tu), name);
    const s = q.simpsonXU(x, y, uy);
    close(s.value, Number(ss), sc, name);
    close(s.uncertainty, Number(su), Number(su), name);
    close(q.trapezoidXYU(x, ux, y, uy).uncertainty, Number(xyu), Number(xyu), name);
    const w = q.weightsTrapezoidX(x);
    close(q.integralUWithCommon(w, y, uy, 0.05).uncertainty, Number(commonU), Number(commonU), name);
    if (covs !== '-') {
      const ref = Number(r[15]);
      close(q.integralUCov(w, y, list(covs)).uncertainty, ref, Math.max(ref, 1e-3), name);
    }
  } else if (r[0] === 'peak') {
    const u = q.peakAreaWithBaseline(list(r[2]), list(r[3]), list(r[4]), Number(r[5]), Number(r[6]), Number(r[7]));
    close(u.value, Number(r[8]), Number(r[9]), r[1]);
    close(u.uncertainty, Number(r[10]), Number(r[10]), r[1]);
  } else if (r[0] === 'between') {
    const want = list(r[5]);
    closeAll(q.weightsBetween(list(r[2]), Number(r[3]), Number(r[4])), want, maxAbs(want), r[1]);
  }
}
assert.deepEqual(counts, { case: 40, peak: 10, between: 10, poly: 20 });

// Hand case of the task text, then invalid input.
assert.deepEqual(Array.from(q.cumulativeTrapezoidX([0, 1, 3], [1, 2, 4])), [0, 1.5, 7.5]);
assert.throws(() => q.simpsonX([0, 1, 1], [1, 1, 1]), e => e instanceof QuadError && e.code === CODE.INVALID_INPUT);
assert.throws(() => q.trapezoidXU([0, 1], [1, 1], [-1, 0]), e => e instanceof QuadError && e.code === CODE.INVALID_INPUT);
assert.throws(() => q.cumulativeTrapezoidX([0, 1], [1]), e => e instanceof QuadError && e.code === CODE.INVALID_INPUT);
assert.equal(q.trapezoidXU([0, 1, 3], [1, 2, 4], [0.1, 0.1, 0.1]).value, 7.5);
// Single precision uses the f32 module functions.
assert.equal(quad.f32.simpsonX([0, 1, 2], [0, 1, 4]), Math.fround(8 / 3));
console.log('wasm sampled replay ok', JSON.stringify(counts));
