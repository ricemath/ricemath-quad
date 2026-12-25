#!/usr/bin/env bash
# Build and test the Fortran binding with fpm against the release C library.
# Usage: fortran/run_tests.sh [LIBRARY_DIR [RESULTS_FILE]]
# LIBRARY_DIR holds libricemath_quad_capi.so (default: target/release of this repository).
# RESULTS_FILE is the fixture_results.tsv of the repository (default: none; the replay test skips).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
libdir="$(cd "${1:-$here/../target/release}" && pwd)"
[ -f "$libdir/libricemath_quad_capi.so" ] || { echo "fortran: $libdir/libricemath_quad_capi.so is missing" >&2; exit 1; }
export PATH="$HOME/.local/rlang/bin:$PATH"
if [ -n "${2:-}" ]; then
  RICEMATH_QUAD_RESULTS="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
  export RICEMATH_QUAD_RESULTS
fi
cd "$here"
bash ./check_coverage.sh
fpm test --link-flag "-L$libdir -Wl,-rpath,$libdir"
