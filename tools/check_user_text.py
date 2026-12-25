"""Check that user-facing text has no words from the work on the library.

The site copies the citations of spec/ and the doc comments of src/ to public pages.
This check fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "QUAD-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a name that starts with "QUAD-".

It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/. The key "row:" of a spec file stays: no page shows it.

Usage:
  python3 tools/check_user_text.py --self-test   run the built-in self-test only
  python3 tools/check_user_text.py               check the repository (self-test first)
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"QUAD(?:-[A-Z0-9]+){3,}")
ROW_OR_TASK = re.compile(r"\b(?:Row|task) QUAD-[A-Z0-9]+(?:-[A-Z0-9]+)*")

CITATION_KEYS = ("source:", "via:", "read:", "locator:", "note:")
DOC_PREFIXES = ("//!", "///")

# Work notes in docs/ that no page links to. Each entry: path relative to ROOT -> reason.
WORK_NOTES = {
    "docs/worker-notes/demand-4e138e6ac9ce42dc981e61cef9aacb1d.md":
        "run log of one factory run; no page links to it",
}

# Targets that are scanned as Markdown or plain text.
TEXT_GLOBS = [
    "README.md",
    "CHANGELOG.md",
    "*/README.md",
    "docs/*.md",
    "docs/pages/**/*",
    "docs/guide/**/*",
    "docs/validation/**/*",
]


def check_text(text: str) -> list[str]:
    """Return a list of reasons for one line of text (empty when it is clean)."""
    reasons = []
    if PLAN_ROW.search(text):
        reasons.append("plan row")
    if TASK_NAME.search(text):
        reasons.append("task name")
    if ROW_OR_TASK.search(text):
        reasons.append("Row or task before a task name")
    return reasons


def self_test() -> None:
    """Check that the rules fail on the bad text and pass on a COBOL name."""
    must_fail = [
        "see the plan row for this function",
        "the plan rows of the library",
        "via: QUAD-CAUCHY-PRINCIPAL-VALUE-RS",
        "source: The equations of QUAD-SAMPLED-DATA-WITH-UNCERTAINTY-RS",
        "Row QUAD-CUBATURE-RS writes this module",
        "task QUAD-CAUCHY-PRINCIPAL-VALUE-RS",
    ]
    must_pass = [
        "RM-ADD-OK",
        "MOVE RM-SUM-OK TO RESULT",
        "the text that asked for this function; the source was not read",
    ]
    for text in must_fail:
        if not check_text(text):
            raise SystemExit("check_user_text self-test: expected a failure on: " + text)
    for text in must_pass:
        if check_text(text):
            raise SystemExit("check_user_text self-test: expected a pass on: " + text)
    print("check_user_text self-test: OK")


def in_code_block_lines(lines: list[str]) -> Iterator[tuple]:
    """Yield (number, text) for lines that are not inside a Markdown code fence."""
    fenced = False
    for number, text in enumerate(lines, start=1):
        if text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, text


def text_files() -> Iterator[Path]:
    """Yield each user-facing text file once, skipping work notes listed in WORK_NOTES."""
    seen = set()
    for pattern in TEXT_GLOBS:
        for path in sorted(ROOT.glob(pattern)):
            if not path.is_file():
                continue
            rel = path.relative_to(ROOT).as_posix()
            if rel in WORK_NOTES or rel in seen:
                continue
            seen.add(rel)
            yield path


def _report(found: list[str], rel: str, number: int, reason: str, line: str) -> None:
    found.append(f"{rel}:{number}: {reason}: {line.strip()}")


def _text_problems(found: list[str]) -> None:
    for path in text_files():
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        for number, text in in_code_block_lines(lines):
            for reason in check_text(text):
                _report(found, rel, number, reason, text)


def _spec_problems(found: list[str]) -> None:
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        rel = path.relative_to(ROOT).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            stripped = line.strip().lstrip("- ").strip()
            if not stripped.startswith(CITATION_KEYS):
                continue
            for reason in check_text(line):
                _report(found, rel, number, reason, line)


def _src_doc_problems(found: list[str]) -> None:
    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            if not line.lstrip().startswith(DOC_PREFIXES):
                continue
            for reason in check_text(line):
                _report(found, rel, number, reason, line)


def problems() -> list[str]:
    """Return every user-text problem in the repository, one string per problem."""
    found = []
    _text_problems(found)
    _spec_problems(found)
    _src_doc_problems(found)
    return found


def main(argv: list[str]) -> int:
    """Run the self-test, then the repository check. Return the exit status."""
    self_test()
    if "--self-test" in argv:
        return 0
    found = problems()
    for item in found:
        print(item)
    if found:
        print(f"check_user_text: {len(found)} problem(s) in user-facing text")
        return 1
    print("check_user_text: user-facing text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
