"""Check that the C header and the exported rm_ functions of a static library are equal.

Usage: python3 -I tools/check_c_exports.py <library.a> <header.h> [more headers]

Exports come from `nm -g --defined-only <library>`: each symbol of type T whose name
starts with rm_ (on macOS one leading underscore is removed first).
Declarations come from the headers: comments, preprocessor lines and typedef statements
are removed; a declaration is a file-level statement whose first '(' follows an rm_ name.
Prints each name that is in one list only and exits 1. Exits 1 also when a list is
empty or nm is missing. Standard library only.
"""

import re
import shutil
import subprocess
import sys
from pathlib import Path


def strip_comments(text: str) -> str:
    """Return text with block and line comments replaced by spaces."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", " ", text)


def strip_preprocessor(text: str) -> str:
    """Return text with preprocessor lines (and their backslash continuations) blanked."""
    out: list[str] = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def file_level_statements(text: str) -> list[str]:
    """Return the statements at file level (outside braces and parentheses).

    A statement ends at ';', or at a '}' that returns to file level (a body or a struct).
    The 'extern "C" {' wrapper is removed first, so its closing brace is ignored.
    """
    text = re.sub(r'extern\s+"C"\s*\{', " ", text)
    statements: list[str] = []
    current: list[str] = []
    brace = 0
    paren = 0
    for ch in text:
        if brace == 0 and paren == 0 and ch == ";":
            statements.append("".join(current))
            current = []
            continue
        if ch == "{":
            brace += 1
        elif ch == "}":
            if brace == 0:
                continue
            brace -= 1
            if brace == 0:
                statements.append("".join(current) + " ;")
                current = []
                continue
        elif ch == "(" and brace == 0:
            paren += 1
        elif ch == ")" and brace == 0 and paren > 0:
            paren -= 1
        if brace == 0:
            current.append(ch)
    return statements


def header_names(text: str) -> set[str]:
    """Return the rm_ names declared at file level in one header text."""
    names: set[str] = set()
    text = strip_preprocessor(strip_comments(text))
    for statement in file_level_statements(text):
        words = statement.split()
        if not words or words[0] == "typedef" or "static" in words:
            continue
        head = statement.split("(", 1)
        if len(head) < 2:
            continue
        match = re.search(r"\b(rm_\w+)\s*$", head[0])
        if match:
            names.add(match.group(1))
    return names


def exported_names(library: Path) -> set[str]:
    """Return the rm_ function symbols of type T defined in the library."""
    nm = shutil.which("nm")
    if nm is None:
        sys.exit("check_c_exports: nm is missing")
    run_tool = subprocess.run  # fixed argv list, no shell, no user text
    result = run_tool(
        [nm, "-g", "--defined-only", str(library)],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        sys.exit("check_c_exports: nm failed: " + result.stderr.strip())
    names: set[str] = set()
    for line in result.stdout.splitlines():
        fields = line.split()
        if len(fields) != 3 or fields[1] != "T":
            continue
        name = fields[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith("rm_"):
            names.add(name)
    return names


def main(argv: list[str]) -> int:
    """Compare the library exports with the headers; return the exit code."""
    if len(argv) < 2:
        sys.exit("usage: check_c_exports.py <library.a> <header.h> [more headers]")
    exports = exported_names(Path(argv[0]))
    declared: set[str] = set()
    for path in argv[1:]:
        declared |= header_names(Path(path).read_text(encoding="utf-8"))
    if not exports:
        print("no rm_ functions exported by " + argv[0])
        return 1
    if not declared:
        print("no rm_ declarations found in the headers")
        return 1
    failed = False
    for name in sorted(exports - declared):
        print("exported, not in the header: " + name)
        failed = True
    for name in sorted(declared - exports):
        print("in the header, not exported: " + name)
        failed = True
    if failed:
        return 1
    print(f"header equals exports: {len(exports)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
