"""Make swift/Sources/RiceMathQuad/Quad.swift (the Double and Float functions) from a table.

Usage: gen_swift.py [--check]
Standard library only. The table lists each base name of the C header; the tool fails when the
header has a function that the table does not list, or the table has a name the header lacks.
With --check the tool writes nothing and fails when the file differs.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_quad.h"
OUTPUT = ROOT / "swift" / "Sources" / "RiceMathQuad" / "Quad.swift"
BANNER = "// Made by tools/gen_swift.py from capi/include/ricemath_quad.h. Do not edit by hand.\n"

# Parameter kinds: F callback, FN callback with an array, R real, U UInt32, I Int, O options,
# A array, A2 array of n*n values, A6 and A12 arrays of fixed length, AP array of any length,
# N the length of the first array (C only), D the dimension (C only), W work buffer (C only).
SPECS = [
    ("gauss_legendre", "f:F a:R b:R n:U", "T"),
    ("gauss_kronrod", "f:F a:R b:R pair:U=2", "Rule"),
    ("qag", "f:F a:R b:R pair:U=2 limit:U=50 options:O", "Integral"),
    ("qags", "f:F a:R b:R limit:U=50 options:O", "Integral"),
    ("qagi", "f:F a:R b:R limit:U=50 options:O", "Integral"),
    ("cauchy_pv", "f:F a:R b:R c:R limit:U=50 options:O", "Integral"),
    ("cauchy_pv_infinite", "f:F c:R limit:U=50 options:O", "Integral"),
    ("qagp", "f:F a:R b:R points:AP N limit:U=50 options:O", "Integral"),
    ("tanh_sinh", "f:F a:R b:R options:O", "Integral"),
    ("exp_sinh", "f:F a:R b:R options:O", "Integral"),
    ("sinh_sinh", "f:F options:O", "Integral"),
    ("romberg", "f:F a:R b:R options:O", "Integral"),
    ("adaptive_simpson", "f:F a:R b:R options:O", "Integral"),
    ("trapezoid", "y:A N dx:R", "T"),
    ("trapezoid_x", "x:A y:A N", "T"),
    ("simpson", "y:A N dx:R", "T"),
    ("weights_trapezoid_x", "x:A N", "buf"),
    ("cumulative_trapezoid_x", "x:A y:A N", "buf"),
    ("cumulative_trapezoid", "y:A N dx:R", "buf"),
    ("weights_simpson_x", "x:A N", "buf"),
    ("cumulative_simpson_x", "x:A y:A N", "buf"),
    ("weights_between", "x:A N a:R b:R", "buf"),
    ("simpson_x", "x:A y:A N", "T"),
    ("trapezoid_x_u", "x:A y:A uY:A N", "Uncertain"),
    ("simpson_x_u", "x:A y:A uY:A N W", "Uncertain"),
    ("integral_u_cov", "weights:A y:A cov:A2 N", "Uncertain"),
    ("integral_u_with_common", "weights:A y:A uY:A N uCommon:R", "Uncertain"),
    ("trapezoid_xy_u", "x:A uX:A y:A uY:A N", "Uncertain"),
    ("peak_area_with_baseline", "x:A y:A uY:A N iStart:I iEnd:I nBase:I", "Uncertain"),
    ("epsilon_limit", "terms:A N", "Extrapolation"),
    ("ooura_sin", "f:F omega:R options:O", "Integral"),
    ("ooura_cos", "f:F omega:R options:O", "Integral"),
    ("filon_sin", "f:F a:R b:R omega:R options:O", "Integral"),
    ("filon_cos", "f:F a:R b:R omega:R options:O", "Integral"),
    ("cubature", "f:FN D lower:A upper:A limit:U=50 options:O", "Integral"),
    ("triangle_sym2", "f:FN vertices:A6", "T"),
    ("tetrahedron_sym2", "f:FN vertices:A12", "T"),
    ("triangle_gauss", "f:FN vertices:A6 order:U", "T"),
    ("tetrahedron_gauss", "f:FN vertices:A12 order:U", "T"),
]
# Functions written by hand in Support.swift: C name, Swift call.
HAND = {
    "options_default": "Options.standard",
    "gauss_legendre_order_count": "Quad.gaussLegendreOrderCount",
    "gauss_legendre_order": "Quad.gaussLegendreOrder",
    "pair_points": "Quad.pairPoints",
    "code_name": "Quad.codeName",
    "error_kind": "ErrorKind(code:)",
    "error_kind_name": "Quad.errorKindName",
    "status_name": "Quad.statusName",
    "version": "Quad.version",
}


# Parameters that a caller names.
LABELLED = {"order", "uCommon", "iStart", "iEnd", "nBase"}


def camel(name: str) -> str:
    """snake_case to camelCase."""
    first, *rest = name.split("_")
    return first + "".join(p.capitalize() for p in rest)


def header_names() -> set[str]:
    """Return the base names of the functions in the header (no rm_quad_ prefix, no _f32)."""
    text = re.sub(r"/\*.*?\*/", "", HEADER.read_text(), flags=re.DOTALL)
    names = re.findall(r"\brm_quad_(\w+)\(", text)
    names = [n for n in names if not n.startswith("fn")]
    if not names:
        sys.exit("gen_swift: no function found in the header")
    return {re.sub(r"_f32$", "", n) for n in names}


def _array_check(name: str, kind: str, first: str) -> str:
    """Return the length guard for an array argument that follows the first array."""
    msg = {
        "A": (f"{name}.count == {first}.count", f"length differs from {first}"),
        "A2": (f"{name}.count == {first}.count * {first}.count", "length is not n * n"),
        "A6": (f"{name}.count == 6", "length is not 6"),
        "A12": (f"{name}.count == 12", "length is not 12"),
    }.get(kind)
    if msg is None:
        return ""
    return f'guard {msg[0]} else {{ throw QuadError.invalid("{name}", "{msg[1]}") }}'


def _scalar(name: str, kind: str, default: str, t: str, p: str) -> tuple[str, str, str]:
    """Return the declaration, C argument and extra line for a non-array token."""
    if kind == "F":
        return f"_ {name}: ({t}) throws -> {t}", f"callback{p}, ctx", ""
    if kind == "FN":
        return f"_ {name}: ([{t}]) throws -> {t}", f"callbackN{p}, ctx", ""
    if kind == "R":
        return f"{'' if name in LABELLED else '_ '}{name}: {t}", name, ""
    if kind in ("U", "I"):
        ty = "UInt32" if kind == "U" else "Int"
        label = "" if default or name in LABELLED else "_ "
        return f"{label}{name}: {ty}{default}", name, ""
    return f"options: Options<{t}>? = nil", "&opt", "var opt = cOptions(options)"


def _output(out: str, t: str, sfx: str, first: str) -> tuple[str, str, str]:
    """Extra line, return type and result expression for the output kind."""
    if out == "buf":
        return f"var buf = [{t}](repeating: 0, count: {first}.count)", f"[{t}]", "buf"
    if out == "T":
        return f"var out: {t} = 0", t, "out"
    names = {
        "Rule": "rule",
        "Integral": "integral",
        "Uncertain": "uncertain",
        "Extrapolation": "extrapolation",
    }
    return f"var out = rm_quad_{names[out]}{sfx}()", f"{out}<{t}>", f"{out}<{t}>(out)"


def _wrap(call: str, result: str, body: list[str], ret: str, box: str | None) -> list[str]:
    """Return the statements of the function body, with or without a callback box."""
    if box is None:
        pre, ind = [], "        "
    else:
        pre = [
            f"        return try withoutActuallyEscaping(f) {{ (fe) throws -> {ret} in",
            f"            let box = {box}(fe)",
            "            let ctx = Unmanaged.passUnretained(box).toOpaque()",
        ]
        ind = "            "
    arg = "nil" if box is None else "box"
    lines = pre + [ind + b for b in body]
    lines.extend(
        (
            f"{ind}let code = {call}",
            f"{ind}try finish(code, detail, {arg})",
            f"{ind}return {result}",
        )
    )
    if box is not None:
        lines.append("        }")
    return lines


def _tokens(
    toks: list[str], t: str, p: str
) -> tuple[list[str], list[str], list[str], list[str], str]:
    """Walk the parameter tokens: declarations, C arguments, checks, extras, first array."""
    decl, cargs, checks, extra = [], [], [], []
    first = ""
    for tok in toks:
        if tok == "N":
            cargs.append(f"{first}.count")
        elif tok == "D":
            cargs.append("UInt32(truncatingIfNeeded: lower.count)")
        elif tok == "W":
            extra.append(f"var work = [{t}](repeating: 0, count: {first}.count)")
            cargs.append("&work")
        else:
            name, _, kind = tok.partition(":")
            kind, _, default = kind.partition("=")
            if kind in ("F", "FN", "R", "U", "I", "O"):
                d, c, e = _scalar(name, kind, f" = {default}" if default else "", t, p)
                decl.append(d)
                cargs.append(c)
                extra += [e] if e else []
                continue
            decl.append(f"_ {name}: [{t}]")
            cargs.append(name)
            if not first:
                first = name
            else:
                checks += [c for c in (_array_check(name, kind, first),) if c]
    return decl, cargs, checks, extra, first


def emit(base: str, params: str, out: str, *, single: bool) -> str:
    """Return one Swift function for one precision."""
    t = "Float" if single else "Double"
    sfx = "_f32" if single else ""
    toks = params.split()
    decl, cargs, checks, extra, first = _tokens(toks, t, "F" if single else "D")
    if base == "cubature":
        checks.append(
            "guard upper.count == lower.count else "
            '{ throw QuadError.invalid("upper", "length differs from lower") }'
        )
    oextra, ret, result = _output(out, t, sfx, first)
    extra.append(oextra)
    outarg = "&out" if out != "buf" else "&buf"
    call = f"rm_quad_{base}{sfx}({', '.join([*cargs, outarg, '&detail'])})"
    body = ["var detail = rm_quad_error_detail()", *extra]
    box = None
    if any(k.endswith((":F", ":FN")) for k in toks):
        box = ("BoxN" if ":FN" in params else "Box") + f"<{t}>"
    lines = [f"    public static func {camel(base)}({', '.join(decl)}) throws -> {ret} {{"]
    lines += [f"        {c}" for c in checks]
    lines += _wrap(call, result, body, ret, box)
    lines.append("    }")
    return "\n".join(lines)


def generate() -> str:
    """Return the text of Quad.swift."""
    listed = {s[0] for s in SPECS} | set(HAND)
    names = header_names()
    if names != listed:
        sys.exit(f"gen_swift: header and table differ: {sorted(names ^ listed)}")
    parts = [BANNER, "import CRiceMathQuad\n", "extension Quad {"]
    for base, params, out in SPECS:
        for single in (False, True):
            parts.extend((emit(base, params, out, single=single), ""))
    parts.append("}\n")
    return "\n".join(parts)


def main(argv: list[str]) -> None:
    """Write or check the generated file."""
    wanted = generate()
    if argv[1:] == ["--check"]:
        if not OUTPUT.exists() or OUTPUT.read_text() != wanted:
            sys.exit("gen_swift: Quad.swift is not current; run tools/gen_swift.py")
        print("gen_swift: Quad.swift is current")
        return
    if argv[1:]:
        sys.exit("usage: gen_swift.py [--check]")
    OUTPUT.write_text(wanted)
    print(f"gen_swift: wrote {OUTPUT.relative_to(ROOT)}")


main(sys.argv)
