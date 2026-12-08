import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const wrapperURL = new URL('../../wasm/js/quad.js', import.meta.url);
const read = path => readFile(new URL(path, wrapperURL), 'utf8');
const sorted = names => [...names].sort();
function equalNames(actual, expected, label) {
  assert.deepEqual(sorted(actual), sorted(expected), `${label}: names must match`);
}
function members(source, name) {
  // Closing braces inside method return types are indented or on the method line.
  const body = source.match(new RegExp(`^export interface ${name} \\{\\n([\\s\\S]*?)^\\}`, 'm'));
  assert.ok(body, `missing interface ${name}`);
  const names = [...body[1].matchAll(/^\s+([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)].map(m => m[1]);
  assert.ok(names.length, `${name}: no members found`);
  return names;
}
try {
  assert.equal(process.argv.length, 3, 'usage: node tools/wasm-replay/check-types.mjs <wasm path>');
  const source = await read('./quad.js');
  assert.ok(!/^export\s+(?:\{|default\b)/m.test(source), 'unsupported export { or export default');
  const values = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(m => m[1]);
  const wrapper = await import(wrapperURL);
  equalNames(values, Object.keys(wrapper), 'JavaScript exports');
  const declarations = await read('./quad.d.ts');
  const declared = [...declarations.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  equalNames(declared.filter(m => !['interface', 'type'].includes(m[1])).map(m => m[2]), values, 'value declarations');
  const quad = await wrapper.load(await readFile(process.argv[2]));
  const integrators = members(declarations, 'Integrators');
  const quadMembers = members(declarations, 'Quad');
  equalNames(integrators, Object.keys(quad.f64), 'Integrators f64');
  equalNames(integrators, Object.keys(quad.f32), 'Integrators f32');
  equalNames(quadMembers, Object.keys(quad), 'Quad');
  const pkg = JSON.parse(await read('./package.json'));
  assert.ok(!Object.hasOwn(pkg, 'private'), 'package must not be private');
  assert.equal(pkg.name, '@ricemath/quad', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert.ok(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies field');
  console.log(`types check: ${values.length} exports, ${declared.length} declarations, ${integrators.length * 2 + quadMembers.length} members match`);
} catch (error) {
  console.error(`types check: ${error.message}`);
  process.exitCode = 1;
}
