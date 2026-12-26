"""Check that every function of the C header has a section in the COBOL page.

Usage: check_coverage.py [header [page]]
       check_coverage.py --self-test
A function in HELPERS has no section of its own; the page must name it as rm_quad_<name>.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Name and reason. The reason says where the page explains the function.
HELPERS = {
    "options_default": "the page names it in 'How to call' and 'Functions'",
    "pair_points": "lookup helper named in 'How to call'; used by the replay test",
    "gauss_legendre_order_count": "lookup helper named in 'How to call'",
    "gauss_legendre_order": "lookup helper named in 'How to call'",
    "epsilon_limit": "named in 'How to call'; the replay test calls it",
    "code_name": "name function, named in 'How to call'",
    "error_kind": "name function, named in 'How to read an error'",
    "error_kind_name": "name function, named in 'How to read an error'",
    "status_name": "name function, named in 'How to read an error'",
    "version": "name function, named in 'How to call'",
}


def header_names(header: str) -> list[str]:
    """Return the C names of the header without the prefix and without the _f32 forms."""
    header = re.sub(r"/\*.*?\*/", "", header, flags=re.DOTALL)
    found = re.findall(r"(?:int32_t|uint32_t|const char \*)\s*rm_quad_(\w+)\(", header)
    return sorted({name for name in found if not name.endswith("_f32")})


def gaps(header: str, page: str) -> list[str]:
    """Return the names with no section and no named helper entry."""
    missing = []
    for name in header_names(header):
        if name in HELPERS:
            if f"rm_quad_{name}" not in page:
                missing.append(name)
        elif not re.search(rf"^### {re.escape(name)}$", page, flags=re.MULTILINE):
            missing.append(name)
    return missing


def main() -> int:
    """Report the gaps, or prove that the check names a missing section."""
    header = (ROOT / "capi/include/ricemath_quad.h").read_text()
    page = (ROOT / "cobol/README.md").read_text()
    if sys.argv[1:] == ["--self-test"]:
        damaged = page.replace("### cumulative_simpson_x\n", "### removed\n")
        found = gaps(header, damaged)
        if found != ["cumulative_simpson_x"]:
            print(f"self-test failed: {found}")
            return 1
        print("self-test ok: a missing section is named")
        return 0
    if len(sys.argv) > 1:
        header = Path(sys.argv[1]).read_text()
    if len(sys.argv) > 2:
        page = Path(sys.argv[2]).read_text()
    missing = gaps(header, page)
    for name in missing:
        print(f"cobol/README.md has no section for rm_quad_{name}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
