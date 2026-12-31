step "languages: each language has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo build --offline --locked --release -p ricemath-quad-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_quad_capi.so
