// Exercise the gate's actual Fortran and COBOL coverage checks, including missing plain bindings.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const root = process.cwd();
const gate = readFileSync('tools/gate.sh', 'utf8');

function coverage(language, cwd, source = gate) {
  const title = language === 'fortran' ? 'Fortran: every' : 'COBOL: every';
  const start = source.indexOf(`step "${title}`);
  assert.ok(start >= 0);
  const end = source.indexOf('\nstep ', start + 1);
  assert.ok(end > start);
  return spawnSync('sh', ['-c', `set -eu\nstep() { :; }\nfail() { echo "$*"; exit 1; }\n${source.slice(start, end)}`], {
    cwd,
    encoding: 'utf8',
    timeout: 1000,
  });
}

for (const language of ['fortran', 'cobol']) {
  test(`${language}: actual header is covered or its number forms are deferred`, () => {
    const result = coverage(language, root);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    const page = readFileSync(`${language}/README.md`, 'utf8');
    assert.ok(page.includes('the forms of this language come with its own task'));
  });

  test(`${language}: only forms with declared and bound plain functions may be deferred`, () => {
    const dir = mkdtempSync(join(tmpdir(), 'mie-number-forms-'));
    try {
      for (const folder of ['capi/include', 'fortran/src', 'cobol/test']) {
        mkdirSync(join(dir, folder), { recursive: true });
      }
      const header = join(dir, 'capi/include/ricemath_mie.h');
      const bindings = language === 'fortran'
        ? join(dir, 'fortran/src/ricemath_mie_c.f90')
        : join(dir, 'cobol/test/replay.cob');
      const bound = language === 'fortran' ? 'bind(c, name="rm_mie_example")' : 'CALL "rm_mie_example"';
      const plain = 'int32_t rm_mie_example(double x);\n';
      const forms = ['f32', 'ratio', 'i64'].map(suffix => `int32_t rm_mie_example_${suffix}(void);\n`).join('');
      writeFileSync(bindings, bound);
      writeFileSync(header, plain + forms);
      assert.equal(coverage(language, dir).status, 0);
      // The old unconditional gate must reproduce the retained failure.
      const base = spawnSync('git', ['show', '8aba91c95fcab7c7d7331b96d8eb615ed8834f4d:tools/gate.sh'], { cwd: root, encoding: 'utf8' });
      assert.equal(base.status, 0, base.stderr);
      assert.notEqual(coverage(language, dir, base.stdout).status, 0);
      for (const suffix of ['f32', 'ratio', 'i64']) {
        const unknown = `rm_mie_unknown_${suffix}`;
        writeFileSync(header, plain + forms + `int32_t ${unknown}(void);\n`);
        const result = coverage(language, dir);
        assert.notEqual(result.status, 0);
        assert.ok(result.stdout.includes(unknown));
      }
      // A binding alone does not declare a plain function in the C header.
      writeFileSync(header, forms);
      assert.notEqual(coverage(language, dir).status, 0);
      // A declared plain function must also have its language binding.
      writeFileSync(header, plain + forms);
      writeFileSync(bindings, '');
      const result = coverage(language, dir);
      assert.notEqual(result.status, 0);
      assert.ok(result.stdout.includes('rm_mie_example'));
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}
