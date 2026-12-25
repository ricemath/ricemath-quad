#!/usr/bin/env bash
# Coverage test: every function that capi/include/ricemath_quad.h declares has a quad_<name>
# routine in fortran/src/ricemath_quad.f90, except the names in EXCEPTIONS below.
# Usage: fortran/check_coverage.sh [HEADER [SOURCE]]
# Exit 0 when all is covered; exit 1 and name each missing function otherwise.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
header="${1:-$here/../capi/include/ricemath_quad.h}"
source="${2:-$here/src/ricemath_quad.f90}"

# Reason for every exception: the Fortran binding takes a callback with a c_double argument only,
# so the single precision (_f32) twin of a function that calls back is not offered.
EXCEPTIONS=" adaptive_simpson_f32 cauchy_pv_f32 cauchy_pv_infinite_f32 cubature_f32 exp_sinh_f32
 filon_cos_f32 filon_sin_f32 gauss_kronrod_f32 gauss_legendre_f32 ooura_cos_f32 ooura_sin_f32
 qag_f32 qagi_f32 qagp_f32 qags_f32 romberg_f32 sinh_sinh_f32 tanh_sinh_f32
 tetrahedron_gauss_f32 tetrahedron_sym2_f32 triangle_gauss_f32 triangle_sym2_f32 "
EXCEPTIONS=" $(echo $EXCEPTIONS) "

missing=0
for name in $(grep -o 'rm_quad_[a-z0-9_]*(' "$header" | tr -d '(' | sed 's/^rm_quad_//' | sort -u); do
  case "$EXCEPTIONS" in *" $name "*) continue ;; esac
  if ! grep -qi "^ *subroutine quad_${name}(\|^ *function quad_${name}(" "$source"; then
    echo "coverage: quad_${name} is missing in $source" >&2
    missing=1
  fi
done
if [ "$missing" -eq 0 ]; then
  echo "coverage: every function of the C header is in the Fortran source"
fi
exit "$missing"
