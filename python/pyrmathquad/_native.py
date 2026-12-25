# Copyright (c) 2026 Kevin J. Rice
"""ctypes declarations matching capi/include/ricemath_quad.h."""

import ctypes as ct
import os
import sys
from pathlib import Path

from ._missing import LibraryNotFoundError


def load() -> ct.CDLL:
    """Load the override, else the library of the installed wheel, else the repository build."""
    filenames = {
        "darwin": "libricemath_quad_capi.dylib",
        "win32": "ricemath_quad_capi.dll",
    }
    filename = filenames.get(sys.platform, "libricemath_quad_capi.so")
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_QUAD_LIB")
    if override is not None:
        candidate = override
    elif bundled.is_file():
        candidate = str(bundled)
    else:
        candidate = str(default)
    try:
        return ct.CDLL(candidate)
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_QUAD_LIB={override!r}; wheel library: {bundled}; "
            f"repository library: {default}"
        )
        raise LibraryNotFoundError(message) from error


class RmQuadErrorDetail(ct.Structure):
    """Caller-owned error detail, shared by both precisions."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


rm_quad_error_detail = RmQuadErrorDetail
rm_quad_fn = ct.CFUNCTYPE(ct.c_double, ct.c_double, ct.c_void_p)
rm_quad_fn_f32 = ct.CFUNCTYPE(ct.c_float, ct.c_float, ct.c_void_p)
lib = load()
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    schemas = {
        "options": "epsabs:f epsrel:f max_evaluations:u",
        "integral": "value:f abserr:f evaluations:u steps:u status:i",
        "rule": "result:f abserr:f resabs:f resasc:f evaluations:u",
        "extrapolation": "value:f abserr:f",
    }
    abi = {"f": scalar, "u": ct.c_uint32, "i": ct.c_int32}
    for name, schema in schemas.items():
        fields = [(key, abi[tag]) for key, tag in (item.split(":") for item in schema.split())]
        typename = f"rm_quad_{name}{suffix}"
        globals()[typename] = type(typename, (ct.Structure,), {"_fields_": fields})
    pointer = ct.POINTER(scalar)
    error_pointer = ct.POINTER(rm_quad_error_detail)
    extrapolation = ct.POINTER(globals()[f"rm_quad_extrapolation{suffix}"])
    for name in ("trapezoid", "trapezoid_x", "simpson", "epsilon_limit"):
        function = getattr(lib, f"rm_quad_{name}{suffix}")
        output = extrapolation if name == "epsilon_limit" else pointer
        function.argtypes = (
            [pointer, pointer, ct.c_size_t]
            if name == "trapezoid_x"
            else [pointer, ct.c_size_t] + ([] if name == "epsilon_limit" else [scalar])
        ) + [output, error_pointer]
        function.restype = ct.c_int32
    options_pointer = ct.POINTER(globals()[f"rm_quad_options{suffix}"])
    default = getattr(lib, f"rm_quad_options_default{suffix}")
    default.argtypes, default.restype = [options_pointer], ct.c_int32
    callback = rm_quad_fn_f32 if suffix else rm_quad_fn
    rule_names = (
        "gauss_legendre gauss_kronrod qag qags qagi tanh_sinh "
        "exp_sinh sinh_sinh romberg adaptive_simpson"
    )
    pv_names = "cauchy_pv cauchy_pv_infinite"
    for name in pv_names.split():
        count = 3 if name == "cauchy_pv" else 1
        function = getattr(lib, f"rm_quad_{name}{suffix}")
        function.argtypes, function.restype = (
            [
                callback,
                ct.c_void_p,
                *[scalar] * count,
                ct.c_uint32,
                options_pointer,
                ct.POINTER(globals()[f"rm_quad_integral{suffix}"]),
                error_pointer,
            ],
            ct.c_int32,
        )
    for name in rule_names.split():
        arguments = [callback, ct.c_void_p] + ([] if name == "sinh_sinh" else [scalar, scalar])
        if name in ("gauss_legendre", "gauss_kronrod", "qag"):
            arguments += [ct.c_uint32]
        if name in ("qag", "qags", "qagi"):
            arguments += [ct.c_uint32]
        kind = "rule" if name == "gauss_kronrod" else "integral"
        output = (
            pointer
            if name == "gauss_legendre"
            else ct.POINTER(globals()[f"rm_quad_{kind}{suffix}"])
        )
        if not name.startswith("gauss_"):
            arguments += [options_pointer]
        function = getattr(lib, f"rm_quad_{name}{suffix}")
        function.argtypes, function.restype = (
            [*arguments, output, error_pointer],
            ct.c_int32,
        )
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
