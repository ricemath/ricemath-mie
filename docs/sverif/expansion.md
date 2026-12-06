# Expansion plan after release 0.1 (crate ricemath-mie, catalog shelf row WAVE-4)

Inputs read: PLAN.md (scope, design points, the list "Later, not in 0.1"), spec/ (fields name, functions, summary), the `pub use`
lines of src/lib.rs, PROVENANCE.md. Not read: function bodies, upstream code.
SKIPPED: upstream module of miepython (MIT, not installed, no download tried); Wiscombe (1980) text (not on the machine).
So the upstream function names are not listed; each Sibling row below comes from the PLAN.md list. Needs for it: a session with the package.
Denylist (AGENTS.md section 1): no Numerical Recipes, GSL or other GPL/LGPL code. Oracle routes: O = mpmath 50 digits, X = scipy/numpy
float64, P = property test. Size = rows of size m (a Rust function with spec, oracle and fixtures is 1 to 2 rows; each done-bar
binding, that is C, wasm, Go, ctypes and pyo3, adds a row of its own: count 5 more rows for a public function unless noted).
Already in the crate (not candidates): forward/back amplitude, lidar_ratio, internal_coefficients, HG and Rayleigh phase sampling,
anomalous diffraction, size_distribution means, physical_more helpers.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience (batch) | `mie_efficiencies(x, m, work) -> Result<Efficiencies<T>, Error>` | One call instead of six, one coefficient pass (frequent use: every user of q_ext also asks for q_sca, g) | Design point C7 of PLAN.md; no external source | O (fixture rows of the six) | 1 + 5 | none |
| 2 | Convenience (batch) | `phase_function_table(x, m, mu: &[T], out: &mut [T], work)` | Plot or integrate a phase function without remaking the coefficients per angle (frequent use) | PLAN.md C5, C8 | O, P (integral 1) | 1 + 5 | none |
| 3 | Convenience (inverse) | `index_from_permittivity(eps) -> Result<Complex<T>, Error>` and `permittivity_from_index` | Material tables give eps, the crate takes m (textbook relation m^2 = eps) | Textbook; no licence | O (mpmath.sqrt) | 1 + 5 | none |
| 4 | Convenience (input form) | `q_ext_from_dimensions(radius, wavelength, n_medium, m_abs, work)`: size parameter and relative index inside | Users hold r, lambda, n_medium, not x (physical helpers exist, the join does not) | PLAN.md C9 | O | 1 + 5 | decide the unit rule (C2: caller's unit) |
| 5 | Convenience (normalisation) | `phase_function_degrees(x, m, theta_deg, work)` and `mueller_*_degrees` | Users give theta in degrees; upstream plots use degrees (frequent use) | PLAN.md C2 (mu = cos theta) | O | 1 + 5 | decide whether the crate may offer an angle unit (C2 says no unit types) |
| 6 | Convenience (derived) | `angstrom_exponent(q1, w1, q2, w2)` | Spectral slope of extinction, the standard summary in aerosol work | Textbook definition; no licence | O (mpmath.log), P (power law) | 1 + 5 | none |
| 7 | Convenience (size distribution) | `mean_asymmetry(q_sca, g, weights)` | The size_distribution row has albedo and means but no mean g, which radiative transfer needs | spec/size_distribution.yaml | O, P | 1 + 5 | none |
| 8 | Sibling | Coated sphere: `coated_q_ext`, `coated_q_sca`, `coated_q_back` | PLAN.md reason: stable ratio forms are needed (plain formulas overflow for an absorbing shell); no source of a stable form was read. Still holds. First row of a later release | Paper (Wiscombe 1980 names the method; Bohren and Huffman 1983 gives the series); no code port; miepython MIT not read | O (mpmath at 50 digits, needs no stable form), P (shell index = core index gives the homogeneous result) | 8 to 12 + 5 each | New hard-case set; a new oracle generator; research of a stable form from papers only; owner check of the unit of the layer ratio |
| 9 | Sibling | Cumulative inverse phase function (angle sampling for Monte Carlo) | PLAN.md reason: not in 0.1; HG and Rayleigh sampling exist since, the Mie case does not. Still holds, no allocation allowed so a table must be caller-owned | Method of inverse CDF; no licence | O (mpmath quad), P (monotone, endpoints) | 3 + 5 | Decide the table form (candidate 2 gives the table) |
| 10 | Sibling | Size distributions as integrals over the radius (`lognormal_mean_q_ext`, gamma) | PLAN.md reason: integrals over the radius needed a quadrature rule; the node form now exists, so the closed-form weights are the part left. Partly holds | Textbook; no licence | O (mpmath quad) | 4 + 5 | Gauss-Legendre nodes written from the mathematics (no GSL, no Numerical Recipes) |
| 11 | Sibling | Debye series terms (`debye_term(p, x, m, mu)`) | PLAN.md reason: not in 0.1. Rainbows and glory need it. Still holds | Papers only; no source read | O (mpmath) | 6 + 5 | Research; fixtures for p = 0, 1, 2 |
| 12 | Sibling | Non-spherical particles (T-matrix) | PLAN.md reason: another method. Still holds: another crate | Papers; code of other packages is not read | X is not possible; needs an independent oracle | 20 or more | Another crate (shelf row to be named by the owner); not this crate |
| 13 | Adjacent | Effective medium index (Maxwell Garnett, Bruggeman): `maxwell_garnett(m_host, m_incl, f)` | Mixed grains (soot in water) are modelled by an effective m before the Mie call | Textbook mixing rules; no licence | O (mpmath, with the root of the Bruggeman quadratic by solve) | 1 + 5 | Owner: which crate owns it (proposed: a materials or optics crate) |
| 14 | Adjacent | Refractive index tables (water, ice, dust) | Users need m(lambda) to call anything here | Data with its own source terms: needs an owner check before any table is added | none until a source is chosen | 2 + 5 | Owner check of the licence of each table; the libm-only rule means no file parser; owner crate (proposed: a materials crate) |
| 15 | Adjacent | Rayleigh scattering of air molecules (`air_rayleigh_cross_section`) | Atmospheric users add molecules to aerosols | Paper formulas; data with source terms | O | 2 + 5 | Owner crate (proposed: an atmosphere crate); a source of the depolarization factor |

## Ranked list (best use to size first)

1. `mie_efficiencies` (#1), draft `proposed/mie_efficiencies.yaml`. Decide: the name and field set of `Efficiencies`; does it return `q_pr` (derived)?
2. `phase_function_table` (#2), draft `proposed/phase_function_table.yaml`. Decide: the caller-owned `out` slice and its length error; then #9 may reuse it.
3. `index_from_permittivity` (#3), draft `proposed/index_from_permittivity.yaml`. Decide: the branch of the square root for Im eps = 0 and eps < 0 (metal), and the module (`physical`).
4. `angstrom_exponent` (#6), draft `proposed/angstrom_exponent.yaml`. Decide: the module (`physical` or a later spectral module), and the error for equal wavelengths.
5. `mean_asymmetry` (#7), draft `proposed/mean_asymmetry.yaml`. Decide: the weight convention (shared with `mean_q_sca` in spec/size_distribution.yaml).
6. `q_ext_from_dimensions` (#4), no draft. Decide: the unit rule of C2 (caller's unit) and whether to add six functions or one struct input.
7. Degree forms (#5), no draft. Decide: whether an angle unit is allowed against the "no unit types" line of PLAN.md.
8. Cumulative inverse phase function (#9), no draft. Decide: the table form; depends on #2.
9. Size distributions as integrals (#10), no draft. Decide: which distributions; the quadrature rule written from mathematics.
10. Coated sphere (#8), no draft. Decide: the stable form (research from papers only) and the oracle route; large work, start a milestone.
11. Effective medium (#13), no draft. Decide: the owner crate.
12. Debye series (#11), no draft. Decide: the terms the owner wants and the hard cases.
13. Air Rayleigh cross section (#15), no draft. Decide: the owner crate and the data source.
14. Refractive index tables (#14), no draft. Decide: the licence of each table (owner check) and the owner crate.
15. T-matrix (#12), no draft. Decide: a new crate or not at all.

Note for the later rows: a draft file in `docs/sverif/proposed/` moves to `spec/<name>.yaml` with `status: planned` only when its row starts;
the done bar then needs the C, wasm, Go, ctypes and pyo3 bindings (docs/sverif/dod.md).
