Plan: add anomalous_diffraction_q_ext/q_abs to src/efficiency.rs (K(w) closed form, series for |w|<0.5).
Then generator tools/oracle/gen_anomalous_diffraction.py, data TSVs, tests/anomalous_diffraction.rs, spec yaml.
Turn ~6: read repo patterns (size_distribution row); writing Rust code now.
tests/spec/gen done; running gate
lint fixed; gate rerun, then done
gate green; final commit
