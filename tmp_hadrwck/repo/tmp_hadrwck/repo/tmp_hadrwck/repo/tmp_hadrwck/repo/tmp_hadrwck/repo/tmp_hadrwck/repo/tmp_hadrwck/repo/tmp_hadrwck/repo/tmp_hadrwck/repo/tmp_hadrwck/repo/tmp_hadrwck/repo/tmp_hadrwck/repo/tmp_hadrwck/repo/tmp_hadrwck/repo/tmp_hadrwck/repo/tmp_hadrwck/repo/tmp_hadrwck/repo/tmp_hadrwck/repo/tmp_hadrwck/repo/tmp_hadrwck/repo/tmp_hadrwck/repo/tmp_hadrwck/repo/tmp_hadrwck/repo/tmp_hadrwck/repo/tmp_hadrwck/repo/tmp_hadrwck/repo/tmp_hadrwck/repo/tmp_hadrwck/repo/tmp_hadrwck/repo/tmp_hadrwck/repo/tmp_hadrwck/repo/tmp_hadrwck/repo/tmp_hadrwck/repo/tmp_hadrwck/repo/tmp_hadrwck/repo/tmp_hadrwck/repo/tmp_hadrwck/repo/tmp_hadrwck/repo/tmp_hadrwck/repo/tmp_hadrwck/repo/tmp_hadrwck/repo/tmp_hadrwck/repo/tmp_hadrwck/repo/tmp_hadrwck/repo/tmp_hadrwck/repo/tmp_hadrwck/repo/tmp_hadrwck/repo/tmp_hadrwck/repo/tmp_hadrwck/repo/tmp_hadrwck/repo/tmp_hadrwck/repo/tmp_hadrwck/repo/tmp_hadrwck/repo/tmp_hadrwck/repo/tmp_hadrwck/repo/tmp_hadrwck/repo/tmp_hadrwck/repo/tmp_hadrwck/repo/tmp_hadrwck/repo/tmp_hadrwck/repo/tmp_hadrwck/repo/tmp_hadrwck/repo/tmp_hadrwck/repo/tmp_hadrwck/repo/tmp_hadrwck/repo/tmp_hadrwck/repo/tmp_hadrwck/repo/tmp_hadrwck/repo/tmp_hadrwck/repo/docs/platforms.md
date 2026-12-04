# Platforms

## Release CI: how to run

The `release-ci` workflow runs only when a version tag matching `v*` is pushed,
or when started by hand. To start it by hand, use
`gh workflow run release-ci.yml --ref <branch>` or the repository's Actions page.
The local `tools/gate.sh` remains the check for every change.

The workflow runs these jobs:

- `gate`: `ubuntu-latest`, running `tools/gate.sh` and checking that its final
  line is `GATE GREEN`. It sets up Rust with clippy and rustfmt, the
  `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node.js 22.
  Optional tools that are absent use the gate's own `SKIPPED` paths.
- `native`: `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC), and
  `ubuntu-24.04-arm` (Linux aarch64). Each runs the workspace release tests.
  When `capi/tests/smoke.c` exists, each also builds `ricemath-mie-capi` and
  compiles and runs the C smoke test with its platform's compiler.
- `emulated`: `ubuntu-latest`, using cross-rs with QEMU user emulation in its
  Docker images for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. Each runs the root crate's release tests,
  including fixture replay with the spec tolerances.

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository.

The result table of each run is added to this page by hand after the run.
