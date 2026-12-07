SVERIF definitions of done, written from the inputs only, 2026-12-06, base 51e3538

Input limits. Read: AGENTS.md, PLAN.md (scope, design points C1 to C11, lists of items not in 0.1), PROVENANCE.md, spec/ (fields name, status, functions, summary, range_note), the `pub use` lines of src/lib.rs, the macro-free names in capi/include/ricemath_mie.h, and file names of go/, go/cgo/, wasm/, python/ricemath_mie/. Not read: function bodies, tests/, tools/oracle/, binding test files. SKIPPED: upstream source of miepython (not installed, MIT, no download tried; names taken from PLAN.md and spec fields) and Wiscombe (1980) MIEV0 text (not on the machine; the AGENTS.md denylist and rule 3 forbid writing it from memory). Upstream public function names are therefore not listed: the upstream-coverage statement D1.9 is checked by SVERIF-2 when a copy exists. Routes: O = mpmath 50 digits oracle, X = scipy/numpy float64, S = second mpmath algorithm. "Fresh point" = a point not in tests/fixtures/ or tests/data/, drawn by SVERIF-2 with the oracle.

| id | statement | input | check |
|---|---|---|---|
| D1.1 | Each of these exists in the crate with the spec signature for f32 and f64: coefficients, terms, work_len, q_ext, q_sca, q_abs, q_back, asymmetry, q_pr, amplitude_s1, amplitude_s2, mueller_s11, mueller_s12, mueller_s33, mueller_s34, phase_function, linear_polarization, rayleigh_q_sca, rayleigh_q_abs, rayleigh_q_ext, size_parameter, relative_index, cross_section | PLAN.md "Scope of release 0.1" lines 10-18; src/lib.rs lines 61-69 | `grep -n 'pub use' src/lib.rs` and compare with spec `signatures` |
| D1.2 | Types Complex, Float (sealed, f32 and f64 only) and Error (InvalidInput, NoValue, non_exhaustive) and consts MIN_SIZE_PARAMETER=2^-20, MAX_SIZE_PARAMETER=1e4, MAX_INDEX_MODULUS=1000 are public | PLAN.md C1, C3, C4 | read src/lib.rs lines 56-58; print the const values in a doc example |
| D1.3 | Every spec file with `status: implemented` has each name of its `functions:` field reachable as a public Rust item (module or crate root) | spec/*.yaml `status`, `functions` | script: for each spec, grep name in `pub fn`; list misses |
| D1.4 | Spec rows anomalous_diffraction, edge_amplitudes, internal_coefficients, lidar_ratio, phase_sampling, physical_more, rayleigh_more, size_distribution have no `pub mod` of their own in src/lib.rs (9 modules); each function they name is still a public Rust item somewhere in src/, or SVERIF-2 reports a finding "spec implemented, no public Rust item" (a grep shows henyey_greenstein_phase in src/phase.rs, so some live in other modules) | spec status vs src/lib.rs `pub mod` | `grep -rn 'pub fn <name>' src` per spec function; check reachable from the crate root |
| D1.5 | No `todo!`, `unimplemented!` or stub error remains in src/, capi/src, wasm/src | AGENTS.md "stub holds only its doc"; PLAN.md C11 | `grep -rn 'todo!\|unimplemented!' src capi/src wasm/src` is empty |
| D1.6 | No spec has `status: planned` | spec status | `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.7 | The coated sphere, size-distribution integrals over radius, Debye series, T-matrix, miepython comparison are absent from the public API, or present with a spec (not a silent partial) | PLAN.md "Later, not in 0.1" | read src/lib.rs; list public names not in the scope list |
| D1.8 | Items of the "Later" list that the specs mark implemented (internal coefficients c_n d_n, inverse CDF sampling, size distribution quadrature) are named as a doc finding (PLAN.md out of date), not as a defect | PLAN.md "Later" vs spec/internal_coefficients, phase_sampling, size_distribution | read; report |
| D1.9 | Each public function of upstream miepython (mie, mie_S1_S2, mie_mu_with_uniform_...-type helpers, efficiencies, phase) and of MIEV0 is in scope or in the "Later" list | PLAN.md adjustments 1-6; WAVE-4 row | SKIPPED: upstream not available; SVERIF-2 checks if a copy exists, else reports "not available" |
| D1.10 | Each function exists for both f32 and f64 (generic over Float) where the spec names both | spec `signatures`; PLAN.md "for f32 and f64" | compile a call with f32 and f64 for every public function |
| D2.1 | q_ext, q_sca, q_abs match route O at 20 fresh points (x in [2^-20,1e4], m in 1.0..3 plus absorbing) within the spec k*eps*scale bound | PLAN.md C7, C10; spec validation | fresh oracle points, run the function, compare |
| D2.2 | q_back matches route O at 20 fresh points incl. x=2000 and a metal sphere | PLAN.md C7, adjustment 3 | fresh point |
| D2.3 | asymmetry and q_pr match route O at 20 fresh points; q_pr = q_ext - g*q_sca | C7, spec asymmetry summary | fresh point and identity |
| D2.4 | amplitude_s1 and amplitude_s2 (complex) match route O at 20 fresh (x, m, mu) points, incl. mu = +-1 and 0 | C8 | fresh point |
| D2.5 | mueller_s11, s12, s33, s34 match route O at 20 fresh points | C8 | fresh point |
| D2.6 | phase_function and linear_polarization match route O at 20 fresh points | C8; spec phase | fresh point |
| D2.7 | coefficients a_n, b_n match route O for 9 orders at 20 fresh cases, including orders near n_max | C6; spec coefficients | fresh point |
| D2.8 | terms(x) = floor(x + 8 x^(1/3) + 3) and work_len(x) = 2 terms(x), for 20 fresh x | C5, C6, spec terms | exact integer compare to f64 formula |
| D2.9 | rayleigh_q_sca = (8/3) x^4 |K|^2, rayleigh_q_abs = 4 x Im K, rayleigh_q_ext = sum, K=(m^2-1)/(m^2+2), at 20 fresh points | C9 | fresh point |
| D2.10 | size_parameter = 2 pi r n / wavelength, relative_index = m / n_medium, cross_section = q pi r^2 at 10 fresh points each | C9 | fresh point |
| D2.11 | Route X (scipy spherical_jn, spherical_yn, numpy) agrees with the crate for q_ext, q_sca at 10 fresh points where X is stable (x <= 100) | PROVENANCE.md; PLAN.md sources | route X script |
| D2.12 | Where miepython is installed, q_ext, q_sca, g, S1, S2 agree with it at 10 fresh points to 1e-10 relative (the n_max rule differs; difference stays below the spec bound) | PLAN.md adjustment 6 | route miepython; else write SKIPPED |
| D2.13 | The f64 result of every f32 call is within the f32 bound k*2^-23*scale of the oracle at 10 fresh points per function | C10; spec validation | fresh point with f32 inputs |
| D2.14 | anomalous_diffraction_q_ext/q_abs, lidar_ratio, forward/back amplitudes, internal coefficients, rayleigh backscatter, Henyey-Greenstein phase and sampling, mean efficiencies match their spec formulas at 10 fresh points each (where public) | spec/*.yaml `formula` | fresh point |
| D3.1 | x = 2^-20 and x = 1e4 are accepted by every Mie function; 2^-20 / 2 and 1e4 * 1.0001 give InvalidInput name x | C4; range_note | call |
| D3.2 | |m| = 1000 accepted; |m| slightly above 1000 gives InvalidInput name m; m = 0 gives InvalidInput m | C4 | call |
| D3.3 | m with a negative real or imaginary part gives InvalidInput m | C4; range_note | call |
| D3.4 | mu = -1 and mu = 1 accepted; mu = 1+eps and -1-eps give InvalidInput mu for each of the 8 angle functions | range_note of amplitude, mueller, phase | call |
| D3.5 | NaN for x, m_re, m_im, mu gives InvalidInput with the right name for every function that takes it | C4 | call all functions with NaN per argument |
| D3.6 | +inf and -inf for each float input give InvalidInput (or NoValue only where the spec says so) | C4 | call |
| D3.7 | 0 and negative for x give InvalidInput x (Mie: below 2^-20; rayleigh: x > 0) | range_note | call |
| D3.8 | Subnormal x and subnormal m parts are handled as stated: InvalidInput x for x, a finite result or a stated error for m | range_note | call with f64::MIN_POSITIVE/2 and f32 subnormals |
| D3.9 | f64::MAX and f32::MAX as input never panic or return a non-finite Ok | C4 "NoValue when not finite" | call; check Ok is finite |
| D3.10 | A work slice shorter than work_len(x) by one gives InvalidInput name work for each of the work functions; a longer slice is accepted and the extra entries unchanged | C5; range_note | call |
| D3.11 | Slices a, b in coefficients shorter than terms(x) give InvalidInput a / b; longer give extra entries unchanged | spec coefficients | call |
| D3.12 | Check order is x, m, mu, then slices: with two bad inputs the first in order is named | C4 | call with x and m both bad |
| D3.13 | Regime switch of n_max at small x (x < 1: 3 terms or as terms(x) states) and at x near 2, 1e2, 1e3 gives continuous efficiencies (no jump above the spec bound between x and x(1+1e-9)) | C6; Wiscombe rule | fresh pair points |
| D3.14 | Downward recurrence of D_n(mx) is stable for |m x| >> n_max (x=1e4, m=1000 rejected as above range? SVERIF-2 reads the stated limit) and for absorbing m (m_im up to 1000) results are finite or NoValue | C6; adjustment 3 | call |
| D3.15 | Rayleigh functions: m = i*sqrt(2) (m_re = 0, m_im >= 0) solves m^2 + 2 = 0; near this pole each of the five Rayleigh functions gives a finite value or NoValue | spec rayleigh, rayleigh_more | call |
| D3.16 | Every variant of Error (InvalidInput, NoValue) is reachable from a public call; the NoValue reasons (overflow, zero backscatter, non-finite) are each reachable | C4; spec range_note | one call per variant |
| D3.17 | f32 overflow: a case where f64 gives a finite value above f32::MAX returns NoValue or InvalidInput for the f32 call, not Ok(inf) | C4; task D3 | call |
| D3.18 | x=1e4 with m=1.5+0.1i finishes in under 10 s and uses only the caller's work slice (no_std, no alloc) | PLAN.md owner rules | time; `cargo build --no-default-features` |
| D4.1 | 0 <= q_sca <= q_ext and q_abs = q_ext - q_sca >= 0 (within rounding) at 50 fresh points | physics; C7 | property |
| D4.2 | m real (m_im = 0): q_abs = 0 within the bound; q_ext = q_sca | C7 | property |
| D4.3 | Phase function integrates to 1 over 4 pi sr: (1/2) integral over mu in [-1,1] of 4 pi... i.e. 2 pi times integral of phase over mu = 1, at 10 fresh cases, quadrature error < 1e-6 | C8; phase summary | property, Gauss quadrature at test time |
| D4.4 | q_sca = (1/x^2) 2 * integral of S11-based cross section: integral of (|S1|^2+|S2|^2) dmu equals 2 x^2 q_sca ... SVERIF-2 states the exact constant from C8 | C7, C8 | property |
| D4.5 | S11 = (|S1|^2+|S2|^2)/2, S12 = (|S2|^2-|S1|^2)/2, S33 = Re(S2 S1*), S34 = Im(S2 S1*) hold against amplitude_s1, amplitude_s2 | C8 | identity at 20 points |
| D4.6 | S11^2 = S12^2 + S33^2 + S34^2 (pure Mueller matrix of a sphere) within the bound | C8 | identity |
| D4.7 | linear_polarization = -S12/S11 and lies in [-1,1] | phase summary | identity and range |
| D4.8 | Optical theorem: q_ext = (4/x^2) Re S(0) with S1(mu=1)=S2(mu=1); S1(mu=1) = S2(mu=1) | C7, C8; edge_amplitudes summary | identity |
| D4.9 | q_back = |S1(mu=-1)|^2 * 4/x^2 up to the stated constant; S1(mu=-1) = -S2(mu=-1) | C7, C8 | identity |
| D4.10 | Rayleigh limit: for x = 2^-20..1e-3 and m = 1.473+0.073i, Mie q_sca agrees with rayleigh_q_sca to relative 0.1 x^2, and Mie q_abs agrees with rayleigh_q_abs to relative 1.0 x^2 | C9; adjustment 4 | limit |
| D4.11 | q_abs ~ 4 x Im K in the small sphere limit; q_sca ~ x^4 | C9 | slope on log-log over 3 decades |
| D4.12 | Large-x limit: q_ext approaches 2 for a large sphere (x = 1e3, 1e4, m = 1.33 with m_im = 0.01) within 5 % | physics; van de Hulst | limit |
| D4.13 | m = 1 (no sphere): q_ext, q_sca, q_back = 0 within the bound; coefficients a_n = b_n = 0 | C6 | edge value |
| D4.14 | g in [-1,1]; g -> 0 as x -> 0 for fixed m; q_pr = q_ext - g q_sca | C7 | property |
| D4.15 | Symmetry: at mu = 1, S1 = S2; at mu = -1, S1 = -S2 (from pi_n(-mu) = (-1)^(n-1) pi_n(mu) and tau_n(-mu) = (-1)^n tau_n(mu)) | C8 | identity |
| D4.16 | Continuity in x and m: relative change of q_ext below 1e-6 for dx/x = 1e-9 | C10 | property |
| D4.17 | Round trip: size_parameter(r, w, n) then radius_from_size_parameter returns r within 4 ulp; cross_section then efficiency_from_cross_section returns q | spec physical_more | round trip |
| D4.18 | relative_index(m, n) * n = m within 2 ulp | C9 | round trip |
| D4.19 | Henyey-Greenstein phase integrates to 1; inverse CDF sample at u=0,1 returns mu=-1,1; sample is monotone in u | spec phase_sampling | property |
| D4.20 | Mean efficiencies over one node with weight w equal the single-x efficiencies | spec size_distribution | identity |
| D4.21 | Mie f32 and f64 results agree to the f32 bound for the same inputs | C10 | property |
| D4.22 | Results are deterministic: the same call twice gives bit-identical output, and a dirty work slice gives the same result as a zeroed one | C5 | property |
| D5.1 | C header (capi/include/ricemath_mie.h) exposes mie_<name> and mie_<name>_f32 for every public Rust function in D1.1, D1.4 | header names | script: names in header vs D1 list |
| D5.2 | C error codes: RM_MIE_OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5 map Error variants; mie_error_kind and mie_error_kind_name return these; the detail flags EXPECTED, FOUND, INDEX, EXPECTED_VALUE are set for slice-length errors | header lines 19-28 | C call per variant |
| D5.3 | C null pointer in any pointer argument gives code 3, not a crash | header | C call with NULL |
| D5.4 | C library replays tests/fixtures/values.tsv and values_f32.tsv within route tolerances | PLAN.md C10; AGENTS.md fixture rule | run the C replay and the capi tests |
| D5.5 | wasm (wasm/src/lib.rs, js/mie.js, mie.d.ts) exposes every function of D5.1 and throws an error type with kind for InvalidInput and NoValue | wasm/js/mie.d.ts names | node script call per function and per error |
| D5.6 | wasm replays the fixtures within route tolerances | owner decision plans 13, 41 | node script |
| D5.7 | Go pure (go/*.go: Amplitude, Asymmetry, Backscatter, Coefficients, Efficiency, Mueller, Phase, Physical, Rayleigh) exports each public function, f32 and f64, and errors.go maps InvalidInput and NoValue to distinct error types | `grep -n '^func [A-Z]' go/*.go` | list vs D5.1 |
| D5.8 | Go pure replays the fixtures within tolerances (go/replay_test.go exists; SVERIF-2 runs it) | PLAN.md C10 | `go test ./...` in go/ |
| D5.9 | Go cgo (go/cgo/miecgo.go) exposes every C function and maps codes 0-5 to errors | header | list; call per code |
| D5.10 | Python ctypes (python/ricemath_mie/: _basic, _series, _errors, _native, __init__.pyi) exports every function in `__all__`, MieError, InvalidInputError(ValueError), NoValueError(ArithmeticError); a missing library raises LibraryNotFoundError | python/ricemath_mie/*.py | `python -I -c` import and list `__all__` vs D5.1 |
| D5.11 | Python replays the fixtures within tolerances | owner decision plans 13, 41 | run python tests |
| D5.12 | For 10 fresh points, Rust, C, wasm, Go, Go cgo and Python give bit-identical f64 results (or within 4 ulp where libm differs) | binding rule | cross run |
| D5.13 | Binding surfaces absent from the base (pyo3, SIMD) are not findings; SVERIF-2 lists which surfaces were present | task D5 | `ls` |
| D6.1 | Every public item in src/ has a doc comment with units, valid range, citation and f32 rule | AGENTS.md; task D6 | `cargo doc` with `#![deny(missing_docs)]`; read |
| D6.2 | Each public function doc has one example that compiles and runs | task D6 | `cargo test --doc` |
| D6.3 | Docs name which f32 rule applies: f64 compute and one rounding for formulas with published f64 coefficients, caller's type for general algorithms | owner decision D45 | read docs of each function |
| D6.4 | Each spec has citations with `read` marked truthfully (read: none where not read) and no invented locator | AGENTS.md citation rule; PLAN.md sources | read spec `citations` |
| D6.5 | Docs state the time factor exp(-i omega t), m_im >= 0 for absorbing, and x = 2 pi r n / wavelength | PLAN.md C2 | read module docs |
| D6.6 | Code and docs name no build machine, no development branch, no absolute path | AGENTS.md 1.5 | `grep -rn '/home/\|task/' src docs capi go wasm python` |
| D6.7 | README and PLAN.md scope match the spec statuses (PLAN.md "Later" items already implemented are a doc finding) | PLAN.md vs spec | read |
| D7.1 | Fixtures in tests/fixtures/ and tests/data/ come from tools/oracle generators and the MANIFEST hashes match | AGENTS.md 2 | `python3 tools/check_fixtures.py` |
| D7.2 | No test tolerance is wider than the row bound k*eps*scale of the spec | PLAN.md C10 | grep tolerance constants in tests/; compare |
| D7.3 | No `#[ignore]` without a reason string | task D7 | `grep -rn '#\[ignore' tests src` |
| D7.4 | No test calls the code under test to build its expected value | AGENTS.md 2.4 | read tests/common/ expected-value paths |
| D7.5 | Each test file has tests with checks that fail when the formula is changed (mutation bar) | project mutants gate | `cargo mutants` list of survivors, or spot mutation of 5 formulas |
| D7.6 | `tools/gate.sh` exits 0 with last line GATE GREEN | task | run gate |
