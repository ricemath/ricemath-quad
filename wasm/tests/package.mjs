// npm package test of @ricemath/quad: node --test wasm/tests/package.mjs (under 1 minute).
// Builds with wasm/build-npm.sh, packs wasm/js with npm pack, extracts the tarball into a
// temporary node_modules, imports @ricemath/quad from there, and checks load() with no
// argument and load(bytes) against one recorded row of tests/fixtures/samples.tsv.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));
const npmEnv = { ...process.env, npm_config_offline: 'true', npm_config_audit: 'false',
  npm_config_fund: 'false', npm_config_update_notifier: 'false' };
const tmp = mkdtempSync(join(tmpdir(), 'ricemath-quad-npm-'));
/** @type {{files: {path: string}[], filename: string}} */
let packed;
let app = '';

before(() => {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: ['ignore', 'ignore', 'inherit'] });
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: jsDir, env: npmEnv, encoding: 'utf8' });
  packed = JSON.parse(out)[0];
  app = join(tmp, 'app');
  const target = join(app, 'node_modules', '@ricemath', 'quad');
  mkdirSync(target, { recursive: true });
  execFileSync('tar', ['-xzf', join(tmp, packed.filename), '-C', target, '--strip-components=1']);
});
after(() => rmSync(tmp, { recursive: true, force: true }));

test('build-npm.sh output is in wasm/js and git-ignored', () => {
  for (const file of ['quad.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, file)), `${file} missing`);
    execFileSync('git', ['check-ignore', '-q', join('wasm', 'js', file)], { cwd: root });
  }
  for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.deepEqual(readFileSync(join(jsDir, file)), readFileSync(join(root, file)), file);
  }
});

test('package.json is publishable and matches the root Cargo.toml version', () => {
  assert.ok(!Object.hasOwn(pkg, 'private'));
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(version);
  assert.equal(pkg.version, version[1]);
  assert.equal(pkg.name, '@ricemath/quad');
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.ok(cargo.includes(pkg.repository.url.replace(/^git\+/, '').replace(/\.git$/, '')));
});

test('package.json repository, homepage, bugs and keywords name the root Cargo.toml repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargo.match(/^repository\s*=\s*"([^"]+)"/m);
  assert.ok(repo, 'Cargo.toml has no repository field');
  assert.equal(pkg.repository.url, `git+${repo[1]}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage.startsWith(repo[1]), 'field homepage must start with the Cargo.toml repository');
  assert.ok(pkg.bugs.url.startsWith(repo[1]), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.ok(pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'field keywords must include webassembly and wasm');
});

test('the packed tarball contains no text "ricemath-quad-rust"', () => {
  for (const entry of packed.files) {
    const text = readFileSync(join(app, 'node_modules', '@ricemath', 'quad', entry.path));
    assert.ok(!text.includes('ricemath-quad-rust'), `file ${entry.path} names ricemath-quad-rust`);
  }
});

test('the tarball lists quad.wasm and no file outside "files"', () => {
  const paths = packed.files.map(f => f.path).sort();
  console.log(`npm pack ${packed.filename}: ${paths.join(' ')}`);
  for (const file of pkg.files) assert.ok(paths.includes(file), `${file} not packed`);
  for (const path of paths) {
    assert.ok(path === 'package.json' || pkg.files.includes(path), `${path} is outside "files"`);
  }
});

test('load() with no argument and load(bytes) from the installed package', () => {
  const row = readFileSync(join(root, 'tests', 'fixtures', 'samples.tsv'), 'utf8').split('\n')
    .filter(line => line && !line.startsWith('#')).map(line => line.split('\t'))
    .find(fields => fields[0] === 'simpson' && fields[4] === '-');
  assert.ok(row, 'no evenly spaced simpson row in tests/fixtures/samples.tsv');
  const [, id, , dx, , ys, o, , , tol] = row;
  const script = join(app, 'check.mjs');
  writeFileSync(script, `import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { load } from '@ricemath/quad';
const [ys, dx] = JSON.parse(process.argv[2]);
const wasm = createRequire(import.meta.url).resolve('@ricemath/quad').replace(/quad\\.js$/, 'quad.wasm');
const packaged = await load();
const bytes = await load(await readFile(wasm));
console.log(JSON.stringify({ version: packaged.version,
  packaged: packaged.f64.simpson(ys, dx), bytes: bytes.f64.simpson(ys, dx) }));
`);
  const ysValues = ys.split(',').map(Number);
  const out = JSON.parse(execFileSync(process.execPath, [script, JSON.stringify([ysValues, Number(dx)])],
    { cwd: app, encoding: 'utf8' }));
  assert.equal(typeof out.version, 'string');
  assert.ok(Math.abs(out.packaged - Number(o)) <= Number(tol), `${id}: ${out.packaged} vs ${o} (tol ${tol})`);
  assert.equal(out.bytes, out.packaged);
});
