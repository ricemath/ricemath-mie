// npm package test: node --test wasm/tests/package.mjs (after wasm/build-npm.sh).
// Packs wasm/js, installs the tarball offline in a temporary folder, imports @ricemath/mie from there,
// and checks load() with no argument and load(bytes) against the recorded fixture results.
// Fixture results: the file named by RICEMATH_MIE_RESULTS, else target/wasm/fixture_results.tsv,
// else the output of the fixture_results example.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const packageDir = join(root, 'wasm/js');
const manifest = JSON.parse(readFileSync(join(packageDir, 'package.json'), 'utf8'));
const work = mkdtempSync(join(tmpdir(), 'ricemath-mie-npm-'));
/** @type {{files: {path: string}[], filename: string}} */
let packed;
/** @type {any} */
let installed;

/** Cargo from $CARGO, else PATH, else ~/.cargo/bin. */
function cargo() {
  const home = join(homedir(), '.cargo/bin/cargo');
  return process.env.CARGO ?? (spawnSync('cargo', ['--version']).error && existsSync(home) ? home : 'cargo');
}

/** @type {string[][] | undefined} */
let rows;
function fixtureRows() {
  if (rows) return rows;
  const named = process.env.RICEMATH_MIE_RESULTS;
  const recorded = join(root, 'target/wasm/fixture_results.tsv');
  const text = named ? readFileSync(named, 'utf8')
    : existsSync(recorded) ? readFileSync(recorded, 'utf8')
      : execFileSync(cargo(), ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-mie-wasm',
        '--example', 'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
  rows = text.split('\n').filter((line) => line.startsWith('R\t')).map((line) => line.split('\t'));
  return rows;
}

const view = new DataView(new ArrayBuffer(8));
const fromBits = (text) => { view.setBigUint64(0, BigInt(`0x${text}`), true); return view.getFloat64(0, true); };
const bits = (value) => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };

/** Check every successful f64 and f32 q_ext fixture row through the wrapper's call(). */
function checkFixture(mie) {
  const rows = fixtureRows().filter(([, , name, , , , code]) => name === 'q_ext' && code === '0');
  assert.ok(rows.length > 0, 'no q_ext fixture rows');
  for (const [, precision, name, row, args, , , expected] of rows) {
    const got = mie[precision].call(name, args.split(',').map(fromBits));
    assert.equal(Array.from(got, bits).join(','), expected, `${precision} ${name} ${row}`);
  }
  return rows.length;
}

before(async () => {
  const staged = join(packageDir, 'mie.wasm');
  if (!existsSync(staged)) execFileSync('bash', [join(root, 'wasm/build-npm.sh')], { stdio: 'inherit' });
  for (const file of ['mie.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(packageDir, file)), `wasm/build-npm.sh did not stage ${file}`);
  }
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', work],
    { cwd: packageDir, encoding: 'utf8' });
  [packed] = JSON.parse(out);
  const prefix = join(work, 'install');
  execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    '--prefix', prefix, join(work, packed.filename)], { encoding: 'utf8' });
  const entry = createRequire(join(prefix, 'index.js')).resolve('@ricemath/mie');
  assert.ok(entry.startsWith(join(prefix, 'node_modules')), `resolved outside the install: ${entry}`);
  installed = await import(pathToFileURL(entry).href);
});

after(() => rm(work, { recursive: true, force: true }));

test('package.json is publishable', () => {
  assert.equal(Object.hasOwn(manifest, 'private'), false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(manifest.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
  assert.deepEqual([...manifest.files].sort(),
    ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'mie.d.ts', 'mie.js', 'mie.wasm', 'number-forms.d.ts', 'number-forms.js', 'number-support.js']);
  assert.equal(manifest.name, '@ricemath/mie');
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
});

test('the npm package carries the root licence files byte for byte', () => {
  for (const name of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    const expected = readFileSync(join(root, name));
    assert.deepEqual(readFileSync(join(packageDir, name)), expected, `staged ${name} differs from root`);
    assert.deepEqual(
      readFileSync(join(work, 'install/node_modules/@ricemath/mie', name)),
      expected,
      `packed ${name} differs from root`,
    );
  }
});

// Repository fields must name the current repository (decision D60) and match the root Cargo.toml.
test('package.json repository, homepage, bugs and version match Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository\s*=\s*"([^"]+)"/m)[1];
  const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)[1];
  assert.equal(manifest.repository.url, `git+${repository}.git`,
    `field repository.url must be "git+" + ${repository} + ".git"`);
  assert.equal(manifest.repository.directory, 'wasm/js', 'field repository.directory must be "wasm/js"');
  assert.ok(manifest.homepage?.startsWith(repository), `field homepage must start with ${repository}`);
  assert.ok(manifest.bugs?.url?.startsWith(repository), `field bugs.url must start with ${repository}`);
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, 'field keywords must be a list');
  assert.equal(manifest.version, version, `field version must equal the root Cargo.toml version ${version}`);
});

test('no file of the packed tarball contains ricemath-mie-rust', () => {
  for (const file of packed.files) {
    const bytes = readFileSync(join(work, 'install/node_modules/@ricemath/mie', file.path));
    assert.ok(!bytes.includes('ricemath-mie-rust'), `field files: ${file.path} names ricemath-mie-rust`);
  }
});

test('tarball lists the .wasm file and no file outside "files"', () => {
  const paths = packed.files.map((file) => file.path).sort();
  assert.ok(paths.includes('mie.wasm'), `no mie.wasm in ${paths}`);
  const allowed = new Set([...manifest.files, 'package.json']);
  assert.deepEqual(paths.filter((path) => !allowed.has(path)), []);
  console.log(`npm pack files: ${paths.join(' ')}`);
});

test('load() with no argument loads the packaged module', async () => {
  const mie = await installed.load();
  assert.equal(mie.version, manifest.version);
  checkFixture(mie);
});

test('load(bytes) still works from the installed package', async () => {
  const entry = fileURLToPath(new URL('mie.wasm', pathToFileURL(createRequire(join(work, 'install', 'index.js'))
    .resolve('@ricemath/mie'))));
  const mie = await installed.load(readFileSync(entry));
  checkFixture(mie);
});
