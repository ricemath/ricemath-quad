#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function has a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "every public function keeps its Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do have node && node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-quad --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-quad --features simd
cargo build --offline --locked $J -p ricemath-quad --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_QUAD_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-quad --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
if rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-quad --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
  cargo build --offline --locked $J -p ricemath-quad --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu
else
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed"
fi

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed; aarch64 tests under qemu-user"
elif [ -z "$QEMU" ]; then
  echo "SKIPPED: qemu-aarch64 is not installed; aarch64 tests under qemu-user"
elif ! have aarch64-linux-gnu-gcc >/dev/null; then
  echo "SKIPPED: aarch64-linux-gnu-gcc is not installed; aarch64 tests under qemu-user"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  echo "SKIPPED: sysroot /usr/aarch64-linux-gnu is missing; aarch64 tests under qemu-user"
else
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-quad --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels
fi

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-quad-capi
mkdir -p target/capi

step "C library: header is valid C99 and C++11, and each declared function links"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/link.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/capi/link
  target/capi/link
else
  echo "SKIPPED: cc is not installed; C library header and link check"
fi
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_quad.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: c++ is not installed; C library header check"
fi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_quad_capi -lm -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

step "WebAssembly: module builds; wrapper smoke test and types check under Node"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly checks"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly checks"
else
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-quad-wasm
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm target/wasm/ricemath_quad_wasm.wasm
  node tools/wasm-replay/check-types.mjs target/wasm/ricemath_quad_wasm.wasm
  node tools/wasm-replay/smoke.mjs target/wasm/ricemath_quad_wasm.wasm
fi

step "WebAssembly: fixture replay under Node, same bits as the Rust core (f64 and f32)"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly fixture replay"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly fixture replay"
else
  cargo clippy --offline --locked $J -p ricemath-quad-wasm --features catalog --all-targets -- -D warnings
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-quad-wasm --features catalog
  cp target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm target/wasm/ricemath_quad_wasm_catalog.wasm
  cargo run --offline --locked $J --quiet --release -p ricemath-quad-wasm --features catalog --example catalog_results > target/wasm/catalog_results.tsv
  node tools/wasm-replay/replay.mjs target/wasm/ricemath_quad_wasm_catalog.wasm < target/wasm/catalog_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_quad_wasm.wasm > target/wasm/example.actual
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { printf 'SKIPPED: go is not installed; %s\n' "$1"; return 1; }; }
step "Go: build, vet, standard library only (go/)"
if have_go "build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./...)
  (cd go && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "format checks"; then
  for tool in gofumpt goimports; do
    if ! command -v "$tool" >/dev/null 2>&1; then printf 'SKIPPED: %s is not installed\n' "$tool"; continue; fi
    out=$("$tool" -l go)
    if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "static analysis"; then
  for tool in staticcheck golangci-lint; do
    if command -v "$tool" >/dev/null 2>&1; then
      if [ "$tool" = staticcheck ]; then (cd go && staticcheck ./...)
      else (cd go && golangci-lint run ./...); fi
    else printf 'SKIPPED: %s is not installed\n' "$tool"; fi
  done
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "race tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
    (cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./...)
    (cd go && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then ruff check --config tools/lint/ruff.toml --select ALL python; ruff format --config tools/lint/ruff.toml --check python; fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  cargo clippy --offline --locked $J -p ricemath-quad-capi --features catalog --all-targets -- -D warnings
  cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog --target-dir target/python
  cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/python/release/libricemath_quad_capi.so" RICEMATH_QUAD_CATALOG="$PWD/target/python/catalog_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed; Python package tests"
fi

step "Python: example of docs/python.md, output as in the document"
if command -v python3 >/dev/null 2>&1; then
  mkdir -p target/python
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" python3 python/examples/example.py > target/python/example.actual
  awk '
    $0 == "<!-- expected output of python/examples/example.py -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/python.md > target/python/example.expected
  test -s target/python/example.expected
  diff -u target/python/example.expected target/python/example.actual
else
  echo "SKIPPED: python3 is not installed; Python example"
fi

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
if ! have python3 >/dev/null; then
  echo "SKIPPED: python3 is not installed; pyo3 package"
elif PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])'); [ ! -f "$PY_INC/Python.h" ]; then
  echo "SKIPPED: Python.h is missing; pyo3 package"
elif ! have maturin >/dev/null; then
  echo "SKIPPED: maturin is not installed; pyo3 package"
else
  (
    export CARGO_TARGET_DIR="$PWD/target/pyo3" CARGO_BUILD_JOBS=2
    cargo fmt --manifest-path python/pyo3/Cargo.toml --check
    cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
    cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
    python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/pyo3/wheels", "target/pyo3/site")]'
    maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
    python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
    if python3 -c 'import pytest' >/dev/null 2>&1; then
      PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/python/release/libricemath_quad_capi.so" RICEMATH_QUAD_CATALOG="$PWD/target/python/catalog_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
    else
      echo "SKIPPED: pytest is not installed; pyo3 package tests"
    fi
  )
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  podchecker -warnings -warnings "$f"
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if command -v perlcritic >/dev/null 2>&1; then
  perlcritic --profile perl/.perlcriticrc $PERL_FILES
else
  echo "SKIPPED: perlcritic is not installed"
fi
if grep -rnE '##[[:space:]]*no critic' perl | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z]+::[A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: a '## no critic' line lacks a named policy and ' -- ' reason" >&2
  exit 1
fi

step "Perl: perltidy -st shows no change"
if command -v perltidy >/dev/null 2>&1; then
  for f in $PERL_FILES; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  echo "SKIPPED: perltidy is not installed"
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: FFI::Platypus 2.00 is not installed; Perl tests"
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Test2::V0 is not installed; Perl tests"
else
  cargo build --offline --locked $J --release -p ricemath-quad-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/perl/fixture_results.tsv
  RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" RICEMATH_QUAD_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; functions.json check"
elif [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"
fi

step "Excel: tsc --strict --noEmit"
if ! command -v tsc >/dev/null 2>&1; then
  echo "SKIPPED: tsc is not installed; Excel type check"
else
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --erasableSyntaxOnly --allowImportingTsExtensions --module nodenext \
      --moduleResolution nodenext --target es2022 --skipLibCheck --verbatimModuleSyntax \
      --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" \
      excel/tests/*.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test type check"
  fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line[[:space:]]+[@A-Za-z0-9/_-]+[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: an 'eslint-disable' line lacks a named rule and ' -- ' reason" >&2
  exit 1
fi
if ! command -v eslint >/dev/null 2>&1; then
  echo "SKIPPED: eslint is not installed"
elif [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  echo "SKIPPED: typescript-eslint is not installed"
else
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
fi
if command -v prettier >/dev/null 2>&1; then
  prettier --config excel/package.json --check excel
else
  echo "SKIPPED: prettier is not installed"
fi

step "Excel: manifest check"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; manifest check"
elif [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml does not exist yet"
fi

step "Excel: custom functions under Node over the wasm module"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; Excel custom function tests"
elif [ ! -f target/wasm/ricemath_quad_wasm.wasm ] || [ ! -f target/wasm/catalog_results.tsv ]; then
  echo "SKIPPED: the wasm target is not built; Excel custom function tests"
else
  RICEMATH_QUAD_WASM="$PWD/target/wasm/ricemath_quad_wasm.wasm" RICEMATH_QUAD_RESULTS="$PWD/target/wasm/catalog_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && command -v tsc >/dev/null 2>&1 && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs or tsc is missing; add-in build"
fi

printf '\nGATE GREEN\n'
