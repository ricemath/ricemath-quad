// Force each nonconverged status through the wasm binding, in both precisions, with every field kept.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../../wasm/js/quad.js';

const quad = await load(await readFile(process.argv[2]));
const tight = { epsabs: 1e-30, epsrel: 0 };
const eps = { f64: 2.220446049250313e-16, f32: 1.1920928955078125e-7 };
const cases = precision => {
  const width = 100 * eps[precision], cut = 1 + 0.3 * width;
  return [
    ['evaluation_limit', 'budget', (q, f) => q.qag(f, 0, 1, { epsabs: 1e-14, epsrel: 0, maxEvaluations: 100 }), x => Math.sin(1000 * x)],
    ['roundoff', 'roundoff', (q, f) => q.qags(f, 0, 1, tight), () => 1],
    ['subdivision_limit', 'workspace', (q, f) => q.qag(f, 0, 1, { epsabs: 1e-14, epsrel: 0, limit: 50, maxEvaluations: 1e6 }), x => Math.sin(1000 * x)],
    ['bad_integrand', 'small interval', (q, f) => q.qag(f, 1, 1 + width, { ...tight, limit: 50 }), x => (x < cut ? -1 : 1)],
    ['no_convergence', 'level', (q, f) => q.romberg(f, 0, 1, { ...tight, maxEvaluations: (1 << 19) + 1 }), x => (x === 0 ? 1 : 0)],
    ['divergent', 'divergent', (q, f) => q.qags(f, 0, 1, {}), x => 1 / (x * x)],
  ];
};
let checks = 0;
for (const precision of ['f64', 'f32']) {
  for (const [status, label, call, f] of cases(precision)) {
    let calls = 0;
    const r = call(quad[precision], x => { calls++; return f(x); });
    const at = `${precision} ${label}`;
    assert.deepEqual(Object.keys(r).sort(), ['abserr', 'evaluations', 'status', 'steps', 'value'], at);
    assert.equal(r.status, status, at);
    assert.equal(r.evaluations, calls, `${at}: callback count`);
    assert.ok(Number.isFinite(r.value) && Number.isFinite(r.abserr) && r.abserr >= 0, `${at}: value and abserr`);
    assert.ok(Number.isInteger(r.steps) && r.steps > 0, `${at}: steps`);
    checks++;
  }
}
console.log(`wasm forced status: ${checks} cases, six nonconverged statuses in f64 and f32`);
