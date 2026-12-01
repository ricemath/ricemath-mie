# Release checklist 0.1

This dry run publishes nothing. `publish = false` stays in `Cargo.toml`. The owner does the first publish.
Do not publish from a factory session.

## Owner steps

1. Remove `publish = false` from `Cargo.toml`.
2. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list`.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Tag `v0.1.0`.

## Package file list

Command run for this checklist: `cargo package --offline --locked --list --allow-dirty`.

The list below is that output. `tests/fixtures/` is in the package (three files). `tools/` is in the package
(the gate, the spec and fixture checks, and the oracle). `.cargo_vcs_info.json` and `Cargo.toml.orig` are
added by cargo inside the package; they are not files of the repository.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-2ee4754589424c7a80ff9bc913efc251.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/amplitude.yaml`
- `spec/asymmetry.yaml`
- `spec/backscatter.yaml`
- `spec/coefficients.yaml`
- `spec/efficiency.yaml`
- `spec/mueller.yaml`
- `spec/phase.yaml`
- `spec/physical.yaml`
- `spec/rayleigh.yaml`
- `spec/terms.yaml`
- `src/amplitude.rs`
- `src/asymmetry.rs`
- `src/backscatter.rs`
- `src/bessel.rs`
- `src/coefficients.rs`
- `src/complex.rs`
- `src/efficiency.rs`
- `src/error.rs`
- `src/float.rs`
- `src/lib.rs`
- `src/mueller.rs`
- `src/phase.rs`
- `src/physical.rs`
- `src/rayleigh.rs`
- `tests/amplitude.rs`
- `tests/asymmetry.rs`
- `tests/backscatter.rs`
- `tests/coefficients.rs`
- `tests/common/mod.rs`
- `tests/efficiency.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/mueller.rs`
- `tests/phase.rs`
- `tests/physical.rs`
- `tests/rayleigh.rs`
- `tests/replay_guard.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

`tests/fixtures/` is 2,691,535 bytes (about 2.7 MB): `MANIFEST` 661 bytes, `values.tsv` 1,387,749 bytes,
`values_f32.tsv` 1,303,125 bytes. crates.io refuses a package above 10 MB. The owner decides whether the
package keeps `tests/fixtures/` and `tools/`. This list shows that both are included today. This checklist
does not remove them.

## Open points

From `PLAN.md`, section "Not measured or not done in the seed". The first bullet of that section (stub
tolerances not met, because no crate code existed) is not still open: the function rows are implemented and
`docs/validation-report.json` records a route O error for each public function. These points are still open:

- The truncation rule was measured for `x <= 2000` and at `x = 1e4` for one index; the efficiencies at
  `x = 1e4` have fixture rows for the index 1.33 only (the oracle of a complex index at that size takes too
  long for the generator).
- No comparison with miepython, MIEV0 or another Mie package (not installed, nothing downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. A function of the series costs `O(n_max + abs(m) x)` complex operations.
