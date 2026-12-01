"""Check that every public function in src/**/*.rs has rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the function
returns a Result. Standard library only. Prints file:line and the missing sections;
exit 1 when any is missing.
"""

import re
import sys
from pathlib import Path

PUB_FN = re.compile(r"^(\s*)pub(?:\(crate\))?\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
SKIP_VIS = re.compile(r"^\s*pub\(crate\)")


def doc_block(lines: list[str], idx: int) -> str:
    """Return the text of the /// block above line idx (attributes are skipped)."""
    i = idx - 1
    while i >= 0 and lines[i].lstrip().startswith("#["):
        i -= 1
    block = []
    while i >= 0 and lines[i].lstrip().startswith("///"):
        block.append(lines[i].lstrip()[3:])
        i -= 1
    return "\n".join(reversed(block))


def signature(lines: list[str], idx: int) -> str:
    """Return the signature text from idx up to the opening brace or semicolon."""
    out = []
    for line in lines[idx : idx + 40]:
        out.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(out)


def returns_result(sig: str) -> bool:
    """Return True when the signature returns a Result."""
    head = sig.split("{", maxsplit=1)[0]
    return "->" in head and "Result" in head.split("->", 1)[1]


def check(path: Path) -> list[tuple[int, str, list[str]]]:
    """Return (line, name, missing sections) for each undocumented public function."""
    lines = path.read_text(encoding="utf-8").splitlines()
    bad = []
    in_tests = False
    for n, line in enumerate(lines):
        if line.strip() == "mod tests {" or line.strip().startswith("#[cfg(test)]"):
            in_tests = True
        m = PUB_FN.match(line)
        if not m or in_tests or SKIP_VIS.match(line):
            continue
        doc = doc_block(lines, n)
        need = ["# Usage", "# Examples", "# See also"]
        if returns_result(signature(lines, n)):
            need.append("# Errors")
        missing = [
            s
            for s in need
            if not re.search(r"^\s*" + re.escape(s) + r"\s*$", doc, re.MULTILINE)
        ]
        if missing:
            bad.append((n + 1, m.group(2), missing))
    return bad


def main() -> int:
    """Scan src and return the exit code."""
    root = Path(__file__).resolve().parents[2]
    failed = False
    for path in sorted((root / "src").rglob("*.rs")):
        if "generated" in path.parts:
            continue
        for line, name, missing in check(path):
            failed = True
            print(f"{path.relative_to(root)}:{line}: pub fn {name}: missing {', '.join(missing)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
