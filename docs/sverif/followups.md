Open follow-ups after the independent recheck, 2027-01-01. Grade B.
These rows describe remaining work; this verification task makes no library repair.

KEY_TAIL: SVERIF-FIX-UPSTREAM-EVIDENCE
TITLE: Obtain an approved upstream inventory and numerical comparison
SIZE: m
DEPENDS_ON: none
TEXT: F3, D1.9 and D2.12 remain SKIPPED: upstream not available. The isolated interpreter finds no miepython installation. No MIEV0 implementation is available in the repository. Offline access and provenance rules prevent inventing a comparison. This is an availability limit, not evidence of numerical disagreement. Do not use a denied source; record licence and provenance before reading an additional source.
CRITERIA:
1. Given an approved upstream package or source supplied offline, When its public function inventory is compared with the frozen SVERIF scope, Then every function has a documented scope disposition in docs/sverif/report.md.
2. Given ten fresh tuples and an approved upstream implementation, When the comparison checks q_ext, q_sca, g, S1 and S2, Then the report records the measured differences, normalization and bounds, with a reproducible command; otherwise D1.9 and D2.12 remain SKIPPED with the unavailable-source reason.

KEY_TAIL: SVERIF-FIX-CGO-SURFACE-AND-STATUS
TITLE: Complete the cgo extension surface and status evidence
SIZE: m
DEPENDS_ON: none
TEXT: F3, D5.9 remains SKIPPED. TestUnknownOperation proves status 5 through the real dispatch; TestFixtureAgreement proves the existing 23 numerical operations. go/cgo/doc.go explicitly lists 21 absent extensions. Valid numerical arguments do not induce a panic, so status 4 was not exercised end to end. The passing pure-Go surface test does not close these cgo gaps. This row needs separately authorized binding changes.
The absent extensions are internal_coefficients, forward_amplitude, back_amplitude, q_ext_optical_theorem, lidar_ratio, single_scattering_albedo, mean_q_ext, mean_q_sca, mean_q_abs, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs, rayleigh_q_back, rayleigh_q_ext_second_order, henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section and mass_extinction_coefficient.
CRITERIA:
1. Given the 44-function historical numerical surface, When the cgo export inventory is checked for both precisions, Then each of the 21 listed extensions has a binding and replay evidence, or remains explicitly excluded in docs/sverif/report.md.
2. Given the documented C statuses, When cgo status tests run, Then each tested status has a named test and result; any panic path that cannot be exercised without changing production behavior remains an explicit limit.

KEY_TAIL: SVERIF-FIX-CALIBRATION-REPRODUCIBILITY
TITLE: Resolve the supplementary calibration factor differences
SIZE: m
DEPENDS_ON: none
TEXT: F3, D7.2 remains SKIPPED for calibration reproducibility. python3 -I tools/sverif/recheck_extensions.py reproduces all 676 supplementary reference values and scales in each precision exactly, but two f64 internal_coefficients rows have changed k. For c_2 at x=21.137, the saved k is 32 and the regenerated k is 16; for d_2 at x=0.093, the saved k is 16 and the regenerated k is 32 (m=1.473+0.073i in both). Some route-X last bits also differ. fresh_f64 and fresh_f32 pass the existing row bounds and retained absolute ceilings. This is a reference-calibration limit, not a demonstrated Rust numerical failure. Do not hand-edit the generated table or widen a check to hide the discrepancy.
CRITERIA:
1. Given the unchanged supplementary generator and documented oracle versions, When python3 -I tools/sverif/recheck_extensions.py runs, Then the cause of both calibration-factor differences is explained and any authorized regenerated output is produced through its generator.
2. Given the resolved calibration, When cargo test --offline --locked -j 2 --test sverif runs, Then both precision replays pass their per-point bounds and existing absolute ceilings, and D7.2 has reproducible evidence in docs/sverif/report.md.

D7.6 is pending factory validation. This session did not run the full gate, as instructed.
The factory must run tools/gate.sh and confirm exit 0 and terminal GATE GREEN.
This pending execution does not require a new implementation row.
