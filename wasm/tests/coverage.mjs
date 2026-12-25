// Coverage test of the wasm wrapper: node wasm/tests/coverage.mjs (under 1 second).
// Reads capi/include/ricemath_quad.h and fails when a C function has no method in wasm/js/quad.d.ts
// and is not in the list of exceptions below. Each exception has a reason.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const root = new URL('../../', import.meta.url);
const header = readFileSync(new URL('capi/include/ricemath_quad.h', root), 'utf8');
const types = readFileSync(new URL('wasm/js/quad.d.ts', root), 'utf8');
/** C name without the prefix, and the reason that the function is not a method. */
const exceptions = {
  error_kind: 'the module maps the C code to QuadError itself',
  error_kind_name: 'the module maps the C code to QuadError itself',
  status_name: 'the result object has the status as a string',
  options_default: 'the method defaults() gives the settings',
  gauss_legendre_order_count: 'the order table is inside the module',
  pair_points: 'the pair table is inside the module',
  gauss_legendre_order: 'the order table is inside the module',
  code_name: 'the module maps the C code to QuadError itself',
  version: 'the package.json holds the version',
  qagp: 'not offered in this language; the page names it',
};
const camel = n => n.split('_').map((p, i) => (i ? p[0].toUpperCase() + p.slice(1) : p)).join('');
const names = [...new Set([...header.matchAll(/\brm_quad_(\w+?)\(/g)].map(m => m[1]))].filter(n => !n.endsWith('_f32'));
const missing = names.filter(n => !(n in exceptions) && !new RegExp(`\\b${camel(n)}\\(`).test(types));
assert.deepEqual(missing, [], `functions of the C header that wasm/js/quad.d.ts lacks: ${missing.join(', ')}`);
console.log(`wasm coverage: ${names.length} C functions checked`);
