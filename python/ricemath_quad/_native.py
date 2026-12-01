# Copyright (c) 2026 Kevin J. Rice
"""ctypes declarations matching capi/include/ricemath_quad.h."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The native library could not be loaded."""


def load() -> ct.CDLL:
    """Load the explicit override or the repository release library."""
    filename = {"darwin": "libricemath_quad_capi.dylib", "win32": "ricemath_quad_capi.dll"}
    filename = filename.get(sys.platform, "libricemath_quad_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_QUAD_LIB")
    try:
        return ct.CDLL(override if override is not None else str(default))
    except OSError as error:
        message = f"Cannot load RICEMATH_QUAD_LIB={override!r}; repository library: {default}"
        raise LibraryNotFoundError(message) from error


rm_quad_fn = ct.CFUNCTYPE(ct.c_double, ct.c_double, ct.c_void_p)
rm_quad_fn_f32 = ct.CFUNCTYPE(ct.c_float, ct.c_float, ct.c_void_p)
lib = load()
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    schemas = {
        "options": "epsabs:f epsrel:f max_evaluations:u",
        "integral": "value:f abserr:f evaluations:u steps:u status:i",
        "rule": "result:f abserr:f resabs:f resasc:f evaluations:u",
        "extrapolation": "value:f abserr:f",
        "error": "status:i x:f value:f reason:s",
    }
    types = {"f": scalar, "u": ct.c_uint32, "i": ct.c_int32, "s": ct.c_char * 96}
    for name, schema in schemas.items():
        fields = [
            (field, types[kind]) for field, kind in (item.split(":") for item in schema.split())
        ]
        typename = f"rm_quad_{name}{suffix}"
        globals()[typename] = type(typename, (ct.Structure,), {"_fields_": fields})
    pointer = ct.POINTER(scalar)
    error_pointer = ct.POINTER(globals()[f"rm_quad_error{suffix}"])
    for name in ("trapezoid", "trapezoid_x", "simpson", "epsilon_limit"):
        function = getattr(lib, f"rm_quad_{name}{suffix}")
        output = (
            ct.POINTER(globals()[f"rm_quad_extrapolation{suffix}"])
            if name == "epsilon_limit"
            else pointer
        )
        function.argtypes = (
            [pointer, pointer, ct.c_size_t]
            if name == "trapezoid_x"
            else [pointer, ct.c_size_t] + ([] if name == "epsilon_limit" else [scalar])
        ) + [output, error_pointer]
        function.restype = ct.c_int32
for name, arguments, result in (
    ("gauss_legendre_order_count", [], ct.c_uint32),
    ("gauss_legendre_order", [ct.c_uint32], ct.c_uint32),
    ("pair_points", [ct.c_uint32], ct.c_uint32),
    ("code_name", [ct.c_int32], ct.c_char_p),
    ("status_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
):
    function = getattr(lib, f"rm_quad_{name}")
    function.argtypes, function.restype = arguments, result
