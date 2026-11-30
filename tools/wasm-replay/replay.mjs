// Compare the embedded fixture calls with direct Rust core results, including every result bit.
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, QuadError } from '../../wasm/js/quad.js';

const quad = await load(await readFile(process.argv[2]));
const ex = quad.exports;
if (ex.rm_quad_wasm_catalog_len?.() !== 82) throw Error('catalog exports: expected 82 problems');
if (!Number.isNaN(ex.rm_quad_wasm_catalog_eval(82, 0))) throw Error('catalog bounds');
const view = new DataView(new ArrayBuffer(8));
function number(bits, type) {
  if (type === 'f32') { view.setUint32(0, parseInt(bits, 16)); return view.getFloat32(0); }
  view.setBigUint64(0, BigInt('0x' + bits)); return view.getFloat64(0);
}
function bits(value, type) {
  if (type === 'f32') { view.setFloat32(0, value); return view.getUint32(0).toString(16).padStart(8, '0'); }
  view.setFloat64(0, value); return view.getBigUint64(0).toString(16).padStart(16, '0');
}
const list = (text, type) => text === '-' ? [] : text.split(',').map(x => number(x, type));
function string(ptr) {
  const bytes = new Uint8Array(ex.memory.buffer, ptr);
  return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
}
const names = { qag: 'qag', qags: 'qags', qagi: 'qagi', tanh_sinh: 'tanhSinh',
  exp_sinh: 'expSinh', sinh_sinh: 'sinhSinh', romberg: 'romberg', adaptive_simpson: 'adaptiveSimpson' };
const javascript = {
  runge: p => x => 1.0 / (1.0 + p[0] * x * x),
  lorentz: p => x => 1.0 / ((x - p[0]) * (x - p[0]) + p[1] * p[1]),
  alg2: () => x => 1.0 / ((1.0 + x) * (1.0 + x)),
  alg4: () => x => 1.0 / (1.0 + x * x * x * x),
};
const problems = new Map(), routines = new Set(), failures = [];
let catalog = 0, js = 0, arrays = 0, rows = 0, end;
function compare(at, type, code, expected, call) {
  let result, actual = 0;
  try { result = call(); } catch (error) {
    if (!(error instanceof QuadError)) throw error;
    actual = error.code;
  }
  if (actual !== Number(code)) { failures.push(`${at}: code ${actual} != ${code}`); return; }
  if (actual !== 0) return;
  for (const [key, want] of Object.entries(expected)) {
    const got = key === 'value' || key === 'abserr' ? bits(result[key], type) : String(result[key]);
    if (got !== want) failures.push(`${at}: ${key} ${got} != ${want}`);
  }
}
function cases(fields) {
  const [type, index, routine, ea, er, max, code, value, abserr, evaluations, steps, status] = fields;
  const p = problems.get(index), api = quad[type], name = names[routine];
  if (!p || !name || !api) throw Error('unknown case metadata');
  const options = { epsabs: number(ea, type), epsrel: number(er, type), maxEvaluations: Number(max), pair: 2, limit: 50 };
  const expected = Number(code) === 0 ? { value, abserr, evaluations, steps,
    status: string(ex.rm_quad_wasm_status_name(Number(status))) } : {};
  const call = f => name === 'sinhSinh' ? api[name](f, options) : api[name](f, p.a, p.b, options);
  const at = `C ${p.id} ${routine} ${type}`;
  compare(`${at} catalog`, type, code, expected, () => call(x => ex.rm_quad_wasm_catalog_eval(Number(index), x)));
  catalog++; routines.add(`${type} ${routine}`);
  if (javascript[p.family]) {
    compare(`${at} JavaScript`, type, code, expected, () => call(javascript[p.family](p.params))); js++;
  }
}
function samples(fields) {
  const [type, rule, dx, xs, ys, code, value] = fields;
  const api = quad[type], y = list(ys, type);
  compare(`S ${rule} ${type} array`, type, code, { value }, () => ({ value:
    rule === 'trapezoid_x' ? api.trapezoidX(list(xs, type), y) : api[rule](y, number(dx, type)) }));
  arrays++;
}
function sequences(fields) {
  const [type, terms, code, value, abserr] = fields;
  compare(`Q epsilon_limit ${type} array`, type, code, { value, abserr }, () => quad[type].epsilonLimit(list(terms, type)));
  arrays++;
}
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  if (end !== undefined) throw Error('data after END');
  const [kind, ...fields] = line.split('\t');
  if (kind === 'P') {
    const [index, id, family, a, b, params] = fields;
    if (problems.has(index)) throw Error('duplicate problem');
    problems.set(index, { id, family, a: number(a, 'f64'), b: number(b, 'f64'), params: list(params, 'f64') });
  } else if (kind === 'END') end = Number(fields[0]);
  else {
    if (kind === 'C') cases(fields);
    else if (kind === 'S') samples(fields);
    else if (kind === 'Q') sequences(fields);
    else throw Error(`unknown line kind ${kind}`);
    rows++;
  }
}
if (problems.size !== 82 || end !== rows || rows !== 986) failures.push(`counts: P ${problems.size}, rows ${rows}, END ${end}`);
for (const type of ['f64', 'f32']) for (const routine of Object.keys(names)) {
  if (!routines.has(`${type} ${routine}`)) failures.push(`no call: ${type} ${routine}`);
}
if (failures.length) {
  console.error(failures.slice(0, 20).join('\n')); process.exitCode = 1;
} else console.log(`wasm replay: ${catalog} catalog calls, ${js} JavaScript calls and ${arrays} array calls with equal bits (f64 and f32)`);
