step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
step "JavaScript number forms: shared index and native f32 examples"
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-quad-wasm
node wasm/tests/number_forms.mjs target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm
node wasm/tests/number_forms_examples.mjs target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm
