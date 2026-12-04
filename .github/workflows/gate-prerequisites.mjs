import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, copyFileSync, rmSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const gate = resolve('tools/gate.sh');

function run({ missing, target, rustupFails, module, component, workflow } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'mie-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    if (workflow !== undefined) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/check.yml'), workflow);
    }
    for (const tool of tools) {
      if (tool === missing) continue;
      let body = 'exit 0';
      if (tool === 'rustup') body = rustupFails ? 'exit 9' :
        `printf '%s\\n' ${targets.filter((t) => t !== target).join(' ')}`;
      if (tool === 'cargo') body = `
if [[ "$*" == 'fmt --version' || "$*" == 'clippy --version' ]]; then
  [[ "$1" != '${component ?? ''}' ]]
else
  echo 'unexpected cargo invocation' >&2
  exit 73
fi`;
      if (tool === 'perl' && module?.startsWith('Perl')) body =
        `[[ "$*" != '-M${module.slice(5)} -e1' ]]`;
      if (tool === 'python3' && module === 'Python pytest') body = 'exit 1';
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, 'js-tools') },
      encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failed(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const missing of tools) {
  test(`missing tool ${missing}`, () => failed(run({ missing }),
    `required tool ${missing} is not installed`));
}
for (const target of targets) {
  test(`missing target ${target}`, () => failed(run({ target }),
    `required Rust target ${target} is not installed (rustup target add ${target})`));
}
test('rustup list failure', () => failed(run({ rustupFails: true }),
  'cannot list installed Rust targets'));
for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest']) {
  test(`missing module ${module}`, () => failed(run({ module }),
    `required ${module.split(' ')[0]} module ${module.split(' ')[1]} is missing`));
}
for (const component of ['fmt', 'clippy']) {
  test(`missing component ${component}`, () => failed(run({ component }),
    `required Rust component ${component === 'fmt' ? 'rustfmt' : component} is not installed`));
}
test('unpinned workflow action fails', () => failed(run({ workflow:
  'steps:\n  - uses: actions/checkout@v4\n' }), 'workflow action is not pinned'));
for (const workflow of [undefined,
  'steps:\n  - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n']) {
  test(workflow ? 'pinned workflow action passes' : 'no workflow folder passes', () => {
    const result = run({ workflow });
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stderr, /unexpected cargo invocation/);
  });
}

test('gate keeps only repository-presence skips', () => {
  const source = readFileSync(gate, 'utf8');
  assert.doesNotMatch(source, /\bhave(?:_go|_xll)?\b|CGO_ENABLED=0 go test/);
  const skips = source.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
});

test('release workflow pins actions and runs setup, tests, then gate', () => {
  const workflow = readFileSync(resolve('.github/workflows/release-ci.yml'), 'utf8');
  const result = run({ workflow });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  const setup = workflow.indexOf('- run: bash .github/workflows/gate-setup.sh');
  const tests = workflow.indexOf('- run: node --test .github/workflows/gate-prerequisites.mjs');
  const gateRun = workflow.indexOf('- run: nice -n 10 tools/gate.sh');
  assert.ok(setup >= 0 && setup < tests && tests < gateRun);
  assert.doesNotMatch(workflow, /gate_output=/);
});
