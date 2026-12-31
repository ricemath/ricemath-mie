import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync(new URL('../tools/gate.sh', import.meta.url), 'utf8');
const helpers = gate.slice(gate.indexOf('step()'), gate.indexOf('\n# Either emulator'));
const start = gate.indexOf('step "ARM64 SIMD prerequisites"');
const end = gate.indexOf('step "ARM64 NEON clippy and batch tests"');
assert.ok(start > 0 && end > start);

function run({ emulator = 'qemu-aarch64', compiler = true, target = true } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'mie-neon-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    const stub = (name, body) => writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`,
      { mode: 0o755 });
    if (emulator) stub(emulator, 'exit 0');
    if (compiler) stub('aarch64-linux-gnu-gcc', "printf '/\\n'");
    stub('rustup', target ? "printf 'aarch64-unknown-linux-gnu\\n'" : 'exit 0');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${helpers}\n${gate.slice(start, end)}
printf '%s\\n' "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER" "$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER"`],
    { env: { PATH: bin }, encoding: 'utf8', timeout: 1000 });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

// Given required ARM64 tools, when prerequisites run, then both emulator names work.
for (const emulator of ['qemu-aarch64', 'qemu-aarch64-static']) {
  test(`ARM64 prerequisites accept ${emulator}`, () => {
    const result = run({ emulator });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /aarch64-linux-gnu-gcc/);
    assert.ok(result.stdout.includes(`${emulator} -L /usr/aarch64-linux-gnu`));
  });
}

// Given a missing prerequisite, when checked, then the gate fails and names it.
for (const [options, name] of [
  [{ emulator: null }, 'qemu-aarch64-static'],
  [{ compiler: false }, 'aarch64-linux-gnu-gcc'],
  [{ target: false }, 'aarch64-unknown-linux-gnu'],
]) {
  test(`ARM64 prerequisites fail without ${name}`, () => {
    const result = run(options);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1);
    assert.ok(result.stderr.includes(name), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}
