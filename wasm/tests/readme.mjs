// Given the language pages, run every example and compare its displayed output.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import '../../capi/tests/page-examples.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const page = readFileSync(join(root, 'wasm/js/README.md'), 'utf8');
const work = mkdtempSync(join(tmpdir(), 'ricemath-mie-readme-'));
after(() => rm(work, { recursive: true, force: true }));

test('Given JavaScript examples, when run, then every following output block agrees', () => {
  const wasm = ['target/wasm/ricemath_mie_wasm.wasm', 'target/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm']
    .map((path) => join(root, path)).find(existsSync);
  assert.ok(wasm, 'build the WebAssembly module first');
  const pkg = join(work, 'node_modules/@ricemath/mie');
  mkdirSync(pkg, { recursive: true });
  for (const file of ['mie.js', 'mie.d.ts', 'number-forms.js', 'number-forms.d.ts', 'number-support.js', 'package.json']) copyFileSync(join(root, 'wasm/js', file), join(pkg, file));
  copyFileSync(wasm, join(pkg, 'mie.wasm'));
  const blocks = [...page.matchAll(/```js\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n((?:(?!```)[\s\S])*?)\n```/g)];
  assert.equal(blocks.length, 52);
  assert.equal(blocks.length, [...page.matchAll(/^```js$/gm)].length, 'every example needs an output block');
  const scripts = blocks.map(([, source], i) => {
    // Replay browser fetch with the packaged bytes; all binding and output code runs unchanged.
    const browser = source.includes('fetch(')
      ? 'const fetch = async () => ({ arrayBuffer: async () => (await import("node:fs/promises")).readFile(' + JSON.stringify(wasm) + ') });\n' : '';
    const path = join(work, `example-${i}.mjs`);
    writeFileSync(path, browser + source);
    return path;
  });
  scripts.forEach((path, i) => {
    const run = spawnSync(process.execPath, [path], { encoding: 'utf8', timeout: 1000 });
    assert.equal(run.status, 0, run.stderr);
    assert.equal(run.stdout.trimEnd(), blocks[i][2], `example ${i + 1}`);
  });
});

test('Given public declarations, when the page is checked, then every function has all fields', () => {
  const declarations = readFileSync(join(root, 'wasm/js/mie.d.ts'), 'utf8');
  const names = [...declarations.matchAll(/^  (\w+)\([^\n]+\):/gm)].map((m) => m[1]);
  names.push('load', 'MieError');
  for (const name of names) {
    const section = page.split(`### ${name}\n`)[1]?.split(/\n#{1,3} /)[0];
    assert.ok(section, name);
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${label}:**`), `${name}: ${label}`);
    }
    assert.match(section, /```js\n[\s\S]*?```\n\n```text\n/);
  }
  const headings = [...page.matchAll(/^## .+$/gm)].map((m) => m[0]);
  assert.deepEqual(headings, ['## Install', '## Quick start', '## Functions', '## Errors',
    '## Number types', '## Accuracy', '## Numbers with an uncertainty', '## Release notes', '## Help', '## Technical notes']);
  for (const [, target] of page.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(target.startsWith('https://') || target.startsWith('#'), target);
  }
  assert.ok(page.trimEnd().endsWith('<!-- user-page -->'));
});
