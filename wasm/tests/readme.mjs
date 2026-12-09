// README test: node --test wasm/tests/readme.mjs (after the WebAssembly build step of tools/gate.sh).
// Runs the first "## Example (Node)" block of wasm/js/README.md on the built package and compares its
// output with the "// > " comments. Checks the section order, the https links and the old repository name.
// The built module: target/wasm/ricemath_mie_wasm.wasm, else target/wasm32-unknown-unknown/release/.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const readmePath = join(root, 'wasm/js/README.md');
const lines = readFileSync(readmePath, 'utf8').split('\n');
const work = mkdtempSync(join(tmpdir(), 'ricemath-mie-readme-'));
after(() => rm(work, { recursive: true, force: true }));

const SECTIONS = ['# @ricemath/mie', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** Headings outside code blocks. */
function headings() {
  let fenced = false;
  const found = [];
  for (const line of lines) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && line.startsWith('#')) found.push(line);
  }
  return found;
}

/** Lines of the first js code block after the given heading. */
function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `no section ${heading}`);
  const open = lines.findIndex((line, i) => i > start && line === '```js');
  assert.ok(open >= 0, `no js block in ${heading}`);
  const close = lines.findIndex((line, i) => i > open && line === '```');
  return lines.slice(open + 1, close);
}

test('the first Node example prints the output of its comments', () => {
  const block = firstBlock('## Example (Node)');
  const expected = block.filter((line) => line.includes('// > ')).map((line) => line.split('// > ')[1]);
  assert.ok(expected.length >= 2, 'the example needs expected output in comments');
  const wasm = ['target/wasm/ricemath_mie_wasm.wasm', 'target/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm']
    .map((path) => join(root, path)).find((path) => existsSync(path));
  assert.ok(wasm, 'build the WebAssembly module first');
  // Lay out the package the way npm installs it: mie.js, mie.wasm and the package.json of @ricemath/mie.
  const pkg = join(work, 'node_modules/@ricemath/mie');
  mkdirSync(pkg, { recursive: true });
  for (const file of ['mie.js', 'mie.d.ts', 'package.json']) copyFileSync(join(root, 'wasm/js', file), join(pkg, file));
  copyFileSync(wasm, join(pkg, 'mie.wasm'));
  writeFileSync(join(work, 'example.mjs'), block.join('\n'));
  const run = spawnSync(process.execPath, [join(work, 'example.mjs')], { cwd: work, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.stdout.trimEnd().split('\n'), expected);
});

test('the sections are in the order of the row', () => {
  assert.deepEqual(headings(), SECTIONS);
});

test('every link starts with https:// and no line names ricemath-mie-rust', () => {
  lines.forEach((line, index) => {
    assert.ok(!line.includes('ricemath-mie-rust'), `line ${index + 1} names ricemath-mie-rust: ${line}`);
    for (const [, target] of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(target.startsWith('https://'), `line ${index + 1}: link ${target} does not start with https://`);
    }
    for (const [, target] of line.matchAll(/(?:href|src)="([^"]*)"/g)) {
      assert.ok(target.startsWith('https://'), `line ${index + 1}: link ${target} does not start with https://`);
    }
  });
});
