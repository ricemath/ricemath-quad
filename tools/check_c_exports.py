#!/usr/bin/env python3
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
import subprocess
import sys


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    return re.sub(r"//[^\n]*", " ", text)


def strip_preprocessor(text):
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def file_level_statements(text):
    """Yield the statements at file level (outside braces and parentheses).

    A statement ends at ';', or at a '}' that returns to file level (a body or a struct).
    The 'extern "C" {' wrapper is removed first, so its closing brace is ignored.
    """
    text = re.sub(r'extern\s+"C"\s*\{', " ", text)
    statements = []
    current = []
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


def header_names(text):
    names = set()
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


def exported_names(library):
    try:
        result = subprocess.run(
            ["nm", "-g", "--defined-only", library],
            capture_output=True,
            text=True,
            check=False,
        )
    except FileNotFoundError:
        sys.exit("check_c_exports: nm is missing")
    if result.returncode != 0:
        sys.exit("check_c_exports: nm failed: " + result.stderr.strip())
    names = set()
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


def main(argv):
    if len(argv) < 2:
        sys.exit("usage: check_c_exports.py <library.a> <header.h> [more headers]")
    exports = exported_names(argv[0])
    declared = set()
    for path in argv[1:]:
        with open(path, encoding="utf-8") as handle:
            declared |= header_names(handle.read())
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
    print("header equals exports: %d functions" % len(exports))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
