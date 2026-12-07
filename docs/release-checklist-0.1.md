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

## crates.io package

The `include` key of `Cargo.toml` sets the package files. The gate step `crates.io package: file list
and size` fails on any other path, on a missing required file, and on a gzip archive above 5,000,000 bytes.

Output line of the gate step: not recorded yet (see "Open in this section" below). Its form is
`crates.io package: <count> files, gzip archive <bytes> bytes`.

Extra paths (outside the release files), each read by a test or a build:

| Path | Read by |
| --- | --- |
| `docs/validation-report.json` | `src/lib.rs`, `validation_report_has_all_23_functions_for_both_types` (`include_str!`) |
| `docs/metadata.toml` | `tests/doc_examples.rs` (`include_str!`) |
| `docs/guide/` | `tests/doc_examples.rs`, `readme_and_guide_links_resolve_and_index_covers_tasks` |
| `PLAN.md`, `spec/`, `docs/c-api.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`, `docs/python.md`, `docs/wasm.md` | `readme_and_guide_links_resolve_and_index_covers_tasks` (link targets of `README.md` and `docs/guide/`) |
| `docs/sverif/report.md`, `docs/sverif/dod.md`, `docs/sverif/followups.md` | `tests/sverif.rs`, `report_and_followup_contract` |
| `tools/lint/check_fn_docs.py` | `tests/lint_fn_docs.rs` |
| `tools/oracle/gen_fixtures.py` | `tests/oracle_density.rs`, `density_grids_and_output_safeguards` |

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate `ricemath-mie`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-mie-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments: add the environment `crates-io` with required reviewers.
3. A later version: set `version` in `Cargo.toml`, then push the tag `v<version>`. The job `check` runs
   the gate and `cargo publish --dry-run --locked`; the job `publish-crate` publishes only when the version
   is not on crates.io. `publish = false` stays in `Cargo.toml` until the owner removes it.

Proof, run once (not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.60s``
- `cargo test --offline` in a copy of `package/ricemath-mie-0.1.0/` of the cargo target folder, in a
  temporary folder outside the repository: exit 0. The first two runs failed
  (`readme_and_guide_links_resolve_and_index_covers_tasks`, then `density_grids_and_output_safeguards`);
  each fix added the paths above. The temporary folder was removed. The last captured line (stdout and
  stderr together) was `Doc-tests ricemath_mie`, not the summary line of the doc tests.

Open in this section: the output line of the gate step and the last `test result:` line of the copied
package run. They were not recorded because the session lost its shell (disk quota of the temporary
folder).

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
