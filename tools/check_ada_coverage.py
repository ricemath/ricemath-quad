"""Coverage test of the Ada port (standard library, under 1 second).

Reads capi/include/ricemath_quad.h and fails when a C function (without the prefix rm_quad_)
has no function or procedure of the same name in ada/src/*.ads and is not in EXCEPTIONS.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
# C name -> the reason that Ada has no function of that name.
EXCEPTIONS = {
    "cubature": "adaptive box integral: not in the Ada port; docs/ada.md names it",
    "error_kind": "Ada reports errors as values of Types.Error",
    "error_kind_name": "Ada reports errors as values of Types.Error",
    "code_name": "Ada reports errors as values of Types.Error",
    "status_name": "Ada has the enumeration type Status with its own image",
    "options_default": "Types.Default_Options gives the options",
    "options_default_f32": "Types.Default_Options gives the options",
    "gauss_legendre_order_count": "the order table is in Generated_Tables",
    "gauss_legendre_order": "the order table is in Generated_Tables",
    "pair_points": "the pair table is in Generated_Tables",
    "epsilon_limit": "the epsilon table is private to the body of Generic_Qags",
    "version": "the project file holds the version",
}


def main() -> int:
    """Fail when a C function has no Ada function and no listed reason."""
    header = (ROOT / "capi/include/ricemath_quad.h").read_text()
    names = sorted({m for m in re.findall(r"\brm_quad_(\w+?)\(", header) if not m.endswith("_f32")})
    specs = "\n".join(p.read_text().lower() for p in (ROOT / "ada/src").glob("*.ads"))
    have = set(re.findall(r"\b(?:function|procedure)\s+(\w+)", specs))
    missing = [n for n in names if n not in EXCEPTIONS and n not in have]
    if missing:
        print("check_ada_coverage: C functions with no Ada function: " + ", ".join(missing))
        return 1
    print(f"check_ada_coverage: ok ({len(names)} C functions checked)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
