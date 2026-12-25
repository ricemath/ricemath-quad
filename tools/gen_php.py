"""Make php/src/declarations.h (the C declarations for FFI::cdef) from the C header.

Usage: gen_php.py [--check]
Standard library only. With --check the tool writes nothing and fails when the file differs.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_quad.h"
OUTPUT = ROOT / "php" / "src" / "declarations.h"
BANNER = "/* Made by tools/gen_php.py from capi/include/ricemath_quad.h. Do not edit by hand. */\n"


def declarations(text: str) -> str:
    """Return the header without comments, preprocessor lines and the C++ guard."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("#") or stripped in ('extern "C" {', "}"):
            continue
        lines.append(line.rstrip())
    body = re.sub(r"\n{3,}", "\n\n", "\n".join(lines)).strip() + "\n"
    names = re.findall(r"^typedef .*?\b(\w+);$|^\} (\w+);$", body, flags=re.MULTILINE)
    seen = [a or b for a, b in names]
    if len(seen) != len(set(seen)):
        sys.exit("gen_php: a type is declared more than once")
    if "rm_quad_" not in body or not re.search(r"\brm_quad_\w+\(", body):
        sys.exit("gen_php: no function found in the header")
    return BANNER + "\n" + body


def main(argv: list[str]) -> None:
    """Write or check the declarations file."""
    wanted = declarations(HEADER.read_text())
    if argv[1:] == ["--check"]:
        if not OUTPUT.exists() or OUTPUT.read_text() != wanted:
            sys.exit("gen_php: php/src/declarations.h is not current; run tools/gen_php.py")
        print("gen_php: php/src/declarations.h is current")
        return
    if argv[1:]:
        sys.exit("usage: gen_php.py [--check]")
    OUTPUT.write_text(wanted)
    print(f"gen_php: wrote {OUTPUT.relative_to(ROOT)}")


main(sys.argv)
