step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_forms.py --check
python3 -I tools/gen_python_forms.py --check
node --test tests/c_number_forms_coverage.mjs
python3 -I tools/gen_wasm_forms.py --check
RICEMATH_MIE_WASM="$PWD/target/wasm/ricemath_mie_wasm.wasm" node --test wasm/tests/number-forms.mjs
