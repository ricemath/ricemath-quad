import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, QuadError } from '../../wasm/js/quad.js';

let checks = 0;
function check(test) { test(); checks++; }
function near(actual, expected, bound, label) {
  check(() => assert.ok(Math.abs(actual - expected) <= bound,
    `${label}: ${actual} differs from ${expected} by more than ${bound}`));
}
function failure(call, code, validate = () => true) {
  check(() => assert.throws(call, error => error instanceof QuadError && error.code === code && validate(error)));
}
const statuses = ['converged', 'subdivision_limit', 'roundoff', 'bad_integrand',
  'no_convergence', 'divergent', 'evaluation_limit'];
const f = x => 1 / (1 + x * x);
try {
  assert.equal(process.argv.length, 3, 'usage: node tools/wasm-replay/smoke.mjs <wasm path>');
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  check(() => assert.deepEqual(WebAssembly.Module.imports(module),
    [{ module: 'env', name: 'rm_quad_host', kind: 'function' }]));
  // Count calls at the actual instance boundary, including defaults and allocation.
  let moduleCalls = 0;
  const instantiate = WebAssembly.instantiate;
  let quad;
  try {
    WebAssembly.instantiate = async (...args) => {
      const instance = await instantiate(...args);
      return { exports: Object.fromEntries(Object.entries(instance.exports).map(([name, value]) =>
        [name, typeof value === 'function' ? (...args) => { moduleCalls++; return value(...args); } : value])) };
    };
    quad = await load(module);
  } finally {
    WebAssembly.instantiate = instantiate;
  }
  for (const [precision, bound] of [['f64', 1e-6], ['f32', 1e-2]]) {
    const q = quad[precision];
    const cases = [
      ...['qag', 'qags', 'tanhSinh', 'romberg', 'adaptiveSimpson'].map(name => [name, [0, 1], Math.PI / 4]),
      ['qagi', [0, Infinity], Math.PI / 2], ['expSinh', [0, Infinity], Math.PI / 2],
      ['qagi', [-Infinity, Infinity], Math.PI], ['sinhSinh', [], Math.PI],
    ];
    for (const [name, args, expected] of cases) {
      let calls = 0;
      const result = q[name](x => { calls++; return f(x); }, ...args);
      near(result.value, expected, bound, `${precision}.${name}`);
      check(() => assert.ok(statuses.includes(result.status), `${precision}.${name}: status ${result.status}`));
      check(() => assert.equal(result.evaluations, calls, `${precision}.${name}: callback count`));
    }
    near(q.gaussLegendre(f, 0, 1, 20), Math.PI / 4, bound, `${precision}.gaussLegendre`);
    const rule = q.gaussKronrod(f, 0, 1, 2);
    near(rule.result, Math.PI / 4, bound, `${precision}.gaussKronrod`);
    check(() => assert.equal(rule.evaluations, 21));
    const samples = [1, 4, 9, 16, 25];
    check(() => assert.equal(q.trapezoid(samples, 1), 42));
    check(() => assert.equal(q.trapezoidX([0, 1, 2, 3, 4], samples), 42));
    for (const input of [samples, new Float64Array(samples)]) {
      near(q.simpson(input, 1), 124 / 3, 1e-5, `${precision}.simpson`);
    }
    let sum = 0;
    const partials = Array.from({ length: 10 }, (_, i) => sum += (i % 2 ? -1 : 1) / (i + 1));
    near(q.epsilonLimit(partials).value, Math.LN2, 1e-3, `${precision}.epsilonLimit`);
    failure(() => q.qags(f, 0, 1, { limit: 51 }), 3,
      e => e.codeName === 'invalid_input' && e.reason === 'limit must be 50, 200 or 1000');
    failure(() => q.qags(f, 0, 1, { maxEvaluations: 0 }), 3, e => e.reason.length > 0);
    for (const maxEvaluations of [-1, 1.5]) {
      let calls = 0;
      failure(() => q.qags(() => { calls++; return 1; }, 0, 1, { maxEvaluations }), 3);
      check(() => assert.equal(calls, 0, 'invalid budget must not call integrand'));
    }
    failure(() => q.qags(() => NaN, 0, 1), 2, e => Number.isFinite(e.x));
    failure(() => q.simpson([], 1), 3);
    const before = moduleCalls;
    failure(() => q.trapezoidX([0, 1], [1]), 3);
    check(() => assert.equal(moduleCalls, before, 'mismatched arrays must not call module'));

    const good = q.qags(f, 0, 1);
    const boom = new Error('boom');
    for (let i = 0; i < 20000; i++) {
      check(() => assert.throws(() => q.qags(() => { throw boom; }, 0, 1), e => e === boom));
    }
    const bits = value => Buffer.from(new Float64Array([value]).buffer);
    check(() => assert.deepEqual(bits(q.qags(f, 0, 1).value), bits(good.value), `${precision}: stack recovery`));
    const samples1000 = Array.from({ length: 1000 }, (_, i) => f(i / 999));
    for (let i = 0; i < 100; i++) q.simpson(samples1000, 1);
    const bytes = quad.exports.memory.buffer.byteLength;
    for (let i = 0; i < 20000; i++) q.simpson(samples1000, 1);
    check(() => assert.equal(quad.exports.memory.buffer.byteLength, bytes, `${precision}: allocation recovery`));
  }
  check(() => assert.equal(quad.gaussLegendreOrders.length, 27));
  check(() => assert.equal(quad.gaussLegendreOrders[0], 1));
  check(() => assert.equal(quad.gaussLegendreOrders.at(-1), 128));
  const outer = quad.f64.qags(x => quad.f64.qags(y => x * y, 0, 1).value, 0, 1);
  near(outer.value, 0.25, 1e-9, 'nested qags');
  const snapshot = { ...outer };
  quad.f64.qags(f, 0, 1);
  check(() => assert.deepEqual(outer, snapshot, 'returned outer result survives later calls'));
  const manifest = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  const version = manifest.match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(version, 'root Cargo.toml version line');
  check(() => assert.equal(quad.version, version[1], 'module version'));
  console.log(`wasm smoke: ${checks} checks passed`);
} catch (error) {
  console.error(`wasm smoke: ${error.message}`);
  process.exitCode = 1;
}
