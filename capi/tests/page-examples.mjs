// The existing Node document test imports this C example replay after the C release build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../../', import.meta.url));
const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
const work = mkdtempSync(join(tmpdir(), 'ricemath-mie-c-page-'));
after(() => rm(work, { recursive: true, force: true }));

test('Given C examples, when compiled and run, then every following output block agrees', () => {
  const blocks = [...page.matchAll(/```c\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n((?:(?!```)[\s\S])*?)\n```/g)];
  assert.equal(blocks.length, 50);
  assert.equal(blocks.length, [...page.matchAll(/^int main\(void\)/gm)].length, 'every program needs an output block');
  // Compile once to keep the document replay below a minute.
  const source = blocks.map(([, code], i) => code.replace('int main(void)', `int example_${i}(void)`));
  source.push(`int main(void) { ${blocks.map((_, i) => `if (example_${i}()) return 1;`).join(' ')} return 0; }`);
  writeFileSync(join(work, 'examples.c'), source.join('\n'));
  const build = spawnSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic',
    '-I', join(root, 'capi/include'), join(work, 'examples.c'),
    join(root, 'target/release/libricemath_mie_capi.a'), '-ldl', '-lpthread', '-lm',
    '-o', join(work, 'examples')], { encoding: 'utf8', timeout: 20000 });
  assert.equal(build.status, 0, build.stderr);
  const run = spawnSync(join(work, 'examples'), [], { encoding: 'utf8', timeout: 1000 });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.stdout.trimEnd(), blocks.map((b) => b[2]).join('\n'));
});

test('Given the C header, when compared with the page, then every declaration is documented', () => {
  const header = readFileSync(join(root, 'capi/include/ricemath_mie.h'), 'utf8');
  for (const [declaration, name] of header.matchAll(/^(?:int32_t|const char \*)\s*(rm_mie_\w+)\([^;]+;/gm)) {
    assert.ok(page.includes(declaration), name);
  }
  const headings = [...page.matchAll(/^## .+$/gm)].map((m) => m[0]);
  assert.deepEqual(headings, ['## Install', '## Prebuilt archives', '## Quick start', '## Functions', '## Errors',
    '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
    '## Numbers with an uncertainty']);
  for (const section of page.split(/^### /m).slice(1)) {
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(section.includes(`**${label}:**`), `${section.split('\n')[0]}: ${label}`);
    }
  }
  assert.ok(page.includes('The header also works in C++.'));
  assert.ok(page.includes('## Accuracy'));
  for (const [, target] of page.matchAll(/\]\(([^)]*)\)/g)) {
    assert.ok(target.startsWith('https://') || target.startsWith('#'), target);
  }
  assert.ok(page.trimEnd().endsWith('<!-- user-page -->'));
});
