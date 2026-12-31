import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, copyFileSync, rmSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const realPython = spawnSync('python3', ['-c', 'import sys; print(sys.executable)'], {
  encoding: 'utf8',
}).stdout.trim();
const tools = ['ar', 'as', 'awk', 'basename', 'bash', 'c++', 'cargo', 'cat', 'cc',
  'clang-tidy', 'cmp', 'cobc', 'cp', 'cppcheck', 'cut', 'diff', 'dirname', 'dotnet',
  'env', 'eslint', 'find', 'fpm', 'g++', 'gcc', 'gfortran', 'git', 'gnatcheck',
  'gnatformat', 'gnatprove', 'go', 'gofmt', 'gofumpt', 'goimports', 'golangci-lint',
  'gprbuild', 'gprls', 'grep', 'head', 'jar', 'java', 'javac', 'javadoc', 'kotlinc',
  'ld', 'ln', 'make', 'maturin', 'mh_lint', 'mh_metric', 'mh_style', 'mkdir',
  'mkoctfile', 'mktemp', 'mv', 'nm', 'node', 'octave', 'perl', 'perlcritic',
  'perltidy', 'php', 'pkg-config', 'podchecker', 'prettier', 'prove', 'python3',
  'readlink', 'rm', 'rmdir', 'R', 'Rscript', 'ruff', 'rustc', 'rustup', 'sed', 'sh',
  'sort', 'staticcheck', 'swift', 'swiftc', 'tail', 'tar', 'tee', 'touch', 'tr',
  'tsc', 'uname', 'wc', 'wine', 'x86_64-w64-mingw32-gcc', 'qemu-aarch64-static',
  'aarch64-linux-gnu-gcc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown',
  'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];
const gate = resolve('tools/gate.sh');

let repoList;
function repositoryList() {
  if (repoList === undefined) {
    const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'],
      { encoding: 'utf8' });
    assert.equal(listed.status, 0, listed.stderr);
    repoList = listed.stdout.split('\n').filter((line) => line.trim() !== '');
  }
  return repoList;
}

function run({ missing, target, rustupFails, module, component, workflow, citation, zenodo,
  packageList, cargoExit, localGnatcheck = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'mie-gate-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    copyFileSync(gate, join(root, 'tools/gate.sh'));
    copyFileSync(resolve('CITATION.cff'), join(root, 'CITATION.cff'));
    copyFileSync(resolve('.zenodo.json'), join(root, '.zenodo.json'));
    if (citation !== undefined) writeFileSync(join(root, 'CITATION.cff'), citation);
    if (zenodo !== undefined) writeFileSync(join(root, '.zenodo.json'), zenodo);
    writeFileSync(join(root, 'package-list'), `${(packageList ?? repositoryList()).join('\n')}\n`);
    if (workflow !== undefined) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/check.yml'), workflow);
    }
    for (const tool of tools) {
      if ([missing].flat().includes(tool)) continue;
      let body = 'exit 0';
      if (tool === 'rustup') body = rustupFails ? 'exit 9' :
        `printf '%s\\n' ${targets.filter((t) => t !== target).join(' ')}`;
      if (tool === 'cargo') body = `
if [[ "$*" == 'fmt --version' || "$*" == 'clippy --version' ]]; then
  [[ "$1" != '${component ?? ''}' ]]
elif [[ "$*" == 'package --list --allow-dirty --offline' ]]; then
  printf '%s\\n' "$(< '${join(root, 'package-list')}')"
  exit ${cargoExit ?? 0}
else
  echo 'unexpected cargo invocation' >&2
  exit 73
fi`;
      if (tool === 'perl' && module?.startsWith('Perl:')) body =
        `[[ "$*" != '-M${module.slice(5)} -e1' ]]`;
      if (tool === 'python3') {
        const moduleName = module?.startsWith('Python:') ? module.slice(7) : '';
        const pytestStatus = moduleName ? `[[ "$*" != '-c import ${moduleName}' ]]` : 'exit 0';
        body = `if [[ "\${1-}" == '-c' && "$*" == *'import '* ]]; then
  ${pytestStatus}
  exit $?
fi
if [[ "\${1-}" == '-I' && "\${2-}" == '-' ]]; then
  exec '${realPython}' -I -
fi
exit 0`;
      }
      if (tool === 'Rscript' && module?.startsWith('R:')) body =
        `[[ "$*" != '-e library(${module.slice(2)})' ]]`;
      if (tool === 'php' && module === 'PHP:ffi') body = 'exit 1';
      if (tool === 'gprls' && module === 'Ada:AUnit') body = 'exit 1';
      let toolPath = join(bin, tool);
      if (localGnatcheck && tool === 'gnatcheck') {
        const folder = join(root, '.local/opt/gnatcheck/gate-bin');
        mkdirSync(folder, { recursive: true });
        toolPath = join(folder, tool);
      }
      writeFileSync(toolPath, `#!/bin/bash\n${body}\n`, { mode: 0o755 });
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
    `MISSING TOOL: ${missing}`));
}
for (const target of targets) {
  test(`missing target ${target}`, () => failed(run({ target }),
    `MISSING TOOL: target:${target}`));
}
test('rustup list failure', () => failed(run({ rustupFails: true }),
  'cannot list installed Rust targets'));
for (const module of ['Perl:FFI::Platypus', 'Perl:Test2::V0', 'Python:pytest', 'Python:venv', 'R:testthat', 'R:codetools', 'PHP:ffi', 'Ada:AUnit']) {
  test(`missing module ${module}`, () => failed(run({ module }),
    `MISSING TOOL: ${module}`));
}
for (const component of ['fmt', 'clippy']) {
  test(`missing component ${component}`, () => failed(run({ component }),
    `MISSING TOOL: component:${component}`));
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

test('gate scripts have no missing-tool skips', () => {
  assert.doesNotMatch(readFileSync(gate, 'utf8'), /\bhave(?:_go|_xll)?\b|CGO_ENABLED=0 go test/);
  for (const path of ['tools/gate.sh', 'tools/lint.sh', 'kotlin/gate.sh',
    'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh']) {
    const source = readFileSync(resolve(path), 'utf8');
    assert.doesNotMatch(source, /echo [^\n]*SKIPPED/);
  }
});

test('Ada gate build and test steps fail when gprbuild is missing', () => {
  const source = readFileSync(gate, 'utf8');
  const buildStart = source.indexOf('step "Ada: build with warnings as errors (ada/)"');
  const proveStart = source.indexOf('step "Ada: gnatprove level 2, silver, on the SPARK units"', buildStart);
  const testsStart = source.indexOf('step "Ada: AUnit tests for Float and Long_Float"');
  const perlStart = source.indexOf('mapfile -t PERL_FILES', testsStart);
  assert.ok(buildStart >= 0 && proveStart > buildStart && testsStart > proveStart && perlStart > testsStart);
  for (const block of [source.slice(buildStart, proveStart), source.slice(testsStart, perlStart)]) {
    const script = `set -euo pipefail\nstep() { :; }\nrequire_tool() { echo "MISSING TOOL: $*" >&2; exit 1; }\n${block}`;
    const result = spawnSync('/bin/bash', ['-c', script], { env: { PATH: '/nonexistent' }, encoding: 'utf8' });
    assert.notEqual(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stderr, /gprbuild/);
    assert.match(result.stderr, /MISSING TOOL: gprbuild/);
  }
});

test('release check job is a light check: pinned actions, tests and package, no full gate', () => {
  const workflow = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  const result = run({ workflow });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  const check = workflow.indexOf('\n  check:\n');
  const publish = workflow.indexOf('\n  publish-crate:\n');
  assert.ok(check >= 0 && publish > check);
  const checkJob = workflow.slice(check, publish);
  assert.match(checkJob, /- run: cargo test --workspace --locked --release/);
  assert.match(checkJob, /- run: cargo package --locked/);
  assert.doesNotMatch(checkJob, /tools\/gate\.sh|gate-setup\.sh|gate-prerequisites/);
  assert.doesNotMatch(workflow, /gate_output=/);
});

test('ci workflow runs setup, the prerequisite test and the gate on push and pull request', () => {
  const workflow = readFileSync(resolve('.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  const setup = workflow.indexOf('- run: bash .github/workflows/gate-setup.sh');
  const tests = workflow.indexOf('- run: node --test .github/workflows/gate-prerequisites.mjs');
  const gateRun = workflow.indexOf('- run: nice -n 10 tools/gate.sh');
  assert.ok(setup >= 0 && setup < tests && tests < gateRun);
  const uses = workflow.split('\n').filter((line) => /^\s*(-\s+)?uses:/.test(line));
  assert.equal(uses.length, 1);
  for (const line of uses) {
    assert.match(line, /uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40} # \S/);
  }
  const result = run({ workflow });
  assert.equal(result.status, 73, result.stdout + result.stderr);
});

test('release files pass', () => {
  const result = run();
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stdout, /== release files: CITATION\.cff and \.zenodo\.json/);
  assert.doesNotMatch(result.stderr, /gate: ERROR:/);
});

test('filled doi in .zenodo.json fails the release step', () => {
  const zenodo = JSON.parse(readFileSync(resolve('.zenodo.json'), 'utf8'));
  zenodo.doi = 'filled';
  failed(run({ zenodo: `${JSON.stringify(zenodo, null, 2)}\n` }),
    '.zenodo.json: doi must be empty');
});

test('filled doi in CITATION.cff fails the release step', () => {
  const citation = `${readFileSync(resolve('CITATION.cff'), 'utf8').trimEnd()}\ndoi: "filled"\n`;
  failed(run({ citation }), 'CITATION.cff: doi must be absent or empty');
});

test('crates.io package list of this repository passes', () => {
  const result = run();
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stdout, /== crates\.io package: file list and size/);
  assert.match(result.stdout, /crates\.io package: \d+ files, gzip archive \d+ bytes/);
  assert.doesNotMatch(result.stderr, /gate: ERROR:/);
});

test('crates.io package with an extra path fails and names it', () => failed(
  run({ packageList: [...repositoryList(), 'tools/gate.sh'] }),
  'path is not allowed in the package: tools/gate.sh'));

test('crates.io package without LICENSE-MIT fails', () => failed(
  run({ packageList: repositoryList().filter((path) => path !== 'LICENSE-MIT') }),
  'required file is not in the package: LICENSE-MIT'));

test('crates.io package fails when cargo package fails', () => failed(
  run({ cargoExit: 1 }), 'cargo package --list failed (exit 1)'));

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\n/m);
  assert.match(workflow, /^permissions:\n {2}contents: read\n/m);
  assert.equal(workflow.match(/secrets\./g), null, 'no stored token: no secrets. reference');
  const publish = workflow.indexOf('\n  publish-crate:\n');
  const check = workflow.indexOf('\n  check:\n');
  assert.ok(check >= 0 && publish > check);
  const checkJob = workflow.slice(check, publish);
  assert.doesNotMatch(checkJob, /id-token/);
  assert.doesNotMatch(checkJob, /tools\/gate\.sh/);
  const job = workflow.slice(publish + 1);
  assert.equal((workflow.match(/id-token: write/g) ?? []).length, 1);
  assert.match(job, /^ {4}needs: check$/m);
  assert.match(job, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(job, /^ {4}environment: crates-io$/m);
  assert.match(job, /^ {4}permissions:\n {6}contents: read\n {6}id-token: write$/m);
  assert.match(job, /^ {6}- name: Is this version on crates\.io\n {8}id: exists\n/m);
  assert.match(job, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(job, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(job, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  const steps = job.split(/^ {6}- /m).slice(1);
  const publishSteps = steps.filter((step) => step.startsWith('run: cargo publish --locked\n'));
  assert.equal(publishSteps.length, 1);
  assert.match(publishSteps[0], /^run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  const uses = workflow.split('\n').filter((line) => /^\s*(-\s+)?uses:/.test(line));
  assert.equal(uses.length, 8);
  for (const line of uses) {
    assert.match(line, /uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40} # \S/);
  }
}

test('release workflow publishes from a v tag with trusted publishing and no stored token', () => {
  const workflow = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  checkReleaseWorkflow(workflow);
  const result = run({ workflow });
  assert.equal(result.status, 73, result.stdout + result.stderr);
});

test('release workflow check fails on a stored token, id-token in check, or no environment', () => {
  const workflow = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  checkReleaseWorkflow(workflow);
  const storedToken = workflow.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}');
  const idInCheck = workflow
    .replace('      id-token: write\n', '')
    .replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  const noEnvironment = workflow.replace('    environment: crates-io\n', '');
  for (const mutant of [storedToken, idInCheck, noEnvironment]) {
    assert.notEqual(mutant, workflow);
    assert.throws(() => checkReleaseWorkflow(mutant), assert.AssertionError);
  }
});

// The tools come from the shared gate image. The setup only fetches this repository's crates.
const IMAGE_DIGEST = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
const setupSource = readFileSync(resolve('.github/workflows/gate-setup.sh'), 'utf8');
const ciSource = readFileSync(resolve('.github/workflows/ci.yml'), 'utf8');
test('gate-setup.sh installs no tool', () => {
  assert.doesNotMatch(setupSource,
    /\b(sudo|apt-get|apt|rustup|npm|pip|go install|cargo install|docker|brew|snap)\b/);
});
test('gate-setup.sh fetches every tracked Cargo.lock', () => {
  assert.match(setupSource, /for lock in \$\(git ls-files '\*Cargo\.lock'\); do/);
  assert.match(setupSource, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  const locks = spawnSync('git', ['ls-files', '--', '*Cargo.lock'], { encoding: 'utf8' })
    .stdout.split('\n').filter(Boolean);
  assert.ok(locks.length >= 2, locks.join(','));
});
test('gate job uses the shared image by its sha256 digest', () => {
  assert.match(ciSource, /^ {4}container:\n {6}image: /m);
  assert.ok(ciSource.includes(`image: ${IMAGE_DIGEST}\n`), 'gate job image is not the pinned digest');
});
test('gate checkout has fetch-depth 0', () => {
  assert.match(ciSource, /uses: actions\/checkout@[0-9a-f]{40} # \S+\n {8}with:\n {10}fetch-depth: 0\n/);
});
test('gate job adds the safe.directory line', () => {
  assert.ok(ciSource.includes('- run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n'));
});
test('a missing safe.directory line is detected', () => {
  const stripped = ciSource.replace('- run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n', '');
  assert.ok(!stripped.includes('safe.directory'));
});

// Given several absent tools, when the preflight runs, then every missing name is reported.
test('preflight reports all missing tools before any step', () => {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('require_tools()');
  const end = source.indexOf('\nrequire_target()', start);
  assert.ok(start >= 0 && end > start, 'the aggregate tool check is defined first');
  const result = spawnSync('/bin/bash', ['-c',
    `${source.slice(start, end)}\nrequire_tools absent_one absent_two`], {
    env: { PATH: '/nonexistent' }, encoding: 'utf8',
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /MISSING TOOL: absent_one/);
  assert.match(result.stderr, /MISSING TOOL: absent_two/);
});

// Given several missing programs, when the gate starts, then it reports all before steps.
test('gate preflight reports simultaneous missing programs', () => {
  const result = run({ missing: ['maturin', 'gnatprove', 'kotlinc'] });
  failed(result, 'MISSING TOOL: maturin');
  for (const tool of ['gnatprove', 'kotlinc']) {
    assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`));
  }
  assert.doesNotMatch(result.stdout, /== /);
});

// Given the supported GNATcheck location, when preflight runs, then it finds the program.
test('preflight finds gnatcheck in its supplied PATH location', () => {
  const result = run({ localGnatcheck: true });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});

// Given only the maturin executable, when preflight runs, then no maturin module is needed.
test('preflight requires no Python build or maturin module', () => {
  const source = readFileSync(gate, 'utf8');
  assert.doesNotMatch(source, /Python:(?:maturin|build)\b|import (?:maturin|build)\b/);
  const result = run();
  assert.equal(result.status, 73, result.stdout + result.stderr);
});

// Given a standalone language gate without its compiler, when run, then it fails by name.
for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'],
  ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`${language} gate fails without ${tool}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'mie-language-gate-'));
    try {
      writeFileSync(join(root, 'dirname'), '#!/bin/bash\nexec /usr/bin/dirname "$@"\n',
        { mode: 0o755 });
      const result = spawnSync('/bin/bash', [resolve(language, 'gate.sh')], {
        env: { PATH: root }, encoding: 'utf8', timeout: 1000,
      });
      failed(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

// Given no ruff executable, when the baseline checker runs, then it reports the prerequisite.
test('lint baseline checker fails without ruff', () => {
  const result = spawnSync(realPython, ['-I', '-c', `
import runpy
import shutil
from pathlib import Path
module = runpy.run_path('tools/lint/check_lints.py')
shutil.which = lambda name: None
assert module['check_ruff_baseline'](Path.cwd()) == ['MISSING TOOL: ruff']
`], { encoding: 'utf8', timeout: 1000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
