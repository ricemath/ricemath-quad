"""Check that new exact numbers in the Rust files of tools/exact_scope.txt stay exact.

Rule: an exact number (integer, fraction of two integers, number that a standard
defines, mathematical constant) is rounded to the float type one time only. A
decimal literal of the code (up to the line `#[cfg(test)]`) must be an integer
or have a power of two as denominator (`2.0`, `0.125`, `1e3`), or carry a mark:
  // cited: <source>                  a measured, fitted or chosen number (rule g)
  // cited-begin: <source> ... // cited-end
  // exact-ok: <reason>               a tolerance or limit of an algorithm only
  // exact-ok-begin: <reason> ... // exact-ok-end   a table of constants (rule e)
A mark with no text after the colon stops the check. Run with `python3 -I`.
Option --self-test checks text in memory.
"""

from __future__ import annotations

import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
STOP_LINE = "#[cfg(test)]"
IDENT = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"
MARKS = ("cited", "exact-ok")


class Scanner:
    """Walk Rust text and collect line comments and decimal literals."""

    def __init__(self, text: str) -> None:
        """Start at the first character."""
        self.s = text
        self.i = 0
        self.line = 1
        self.comments: dict[int, str] = {}
        self.literals: list[tuple[int, str]] = []

    def at(self, k: int) -> str:
        """Return the character k places ahead, or an empty string."""
        j = self.i + k
        return self.s[j] if 0 <= j < len(self.s) else ""

    def advance(self, n: int = 1) -> None:
        """Move n characters ahead and count lines."""
        for _ in range(n):
            if self.at(0) == "\n":
                self.line += 1
            self.i += 1

    def line_comment(self) -> None:
        """Read a `//` comment to the end of line."""
        end = self.s.find("\n", self.i)
        end = len(self.s) if end < 0 else end
        self.comments[self.line] = self.s[self.i + 2 : end]
        self.i = end

    def block_comment(self) -> None:
        """Skip a block comment; block comments can be nested."""
        depth = 0
        while self.i < len(self.s):
            two = self.s[self.i : self.i + 2]
            if two == "/*":
                depth += 1
                self.advance(2)
            elif two == "*/":
                depth -= 1
                self.advance(2)
                if depth == 0:
                    return
            else:
                self.advance()

    def string(self) -> None:
        """Skip a string that starts at a quote."""
        self.advance()
        while self.i < len(self.s) and self.at(0) != '"':
            self.advance(2 if self.at(0) == "\\" else 1)
        self.advance()

    def raw_string_hashes(self) -> int:
        """Return the number of `#` of a raw string start here, or -1."""
        k = 1
        while self.at(k) == "#":
            k += 1
        return k - 1 if self.at(k) == '"' else -1

    def raw_string(self, hashes: int) -> None:
        """Skip a raw string that starts at `r`."""
        close = '"' + "#" * hashes
        end = self.s.find(close, self.i + hashes + 2)
        end = len(self.s) if end < 0 else end + len(close)
        self.advance(end - self.i)

    def quote(self) -> None:
        """Skip a character literal, or pass a lifetime."""
        if self.at(1) == "\\":
            end = self.s.find("'", self.i + 3)
            self.advance((len(self.s) if end < 0 else end + 1) - self.i)
        elif self.at(2) == "'":
            self.advance(3)
        else:
            self.advance()

    def word(self) -> None:
        """Skip an identifier or keyword; a raw string prefix starts a raw string."""
        start = self.i
        while self.at(0) and self.at(0) in IDENT:
            self.advance()
        name = self.s[start : self.i]
        if name in ("r", "br") and self.at(0) in ('"', "#"):
            self.i -= 1
            hashes = self.raw_string_hashes()
            if hashes >= 0:
                self.raw_string(hashes)
            else:
                self.i += 1
        elif name == "b" and self.at(0) == '"':
            self.string()

    def digits(self) -> None:
        """Consume digits and underscores."""
        while self.at(0).isdigit() or self.at(0) == "_":
            self.advance()

    def number(self) -> None:
        """Read a number token; record it when it is a decimal literal."""
        start, line = self.i, self.line
        prev, prev2 = self.at(-1), self.at(-2)
        if prev == "." and prev2 != ".":
            self.digits()
            return
        if self.at(0) == "0" and self.at(1) in ("x", "o", "b"):
            self.word()
            return
        is_float = self.float_body()
        suffix = self.suffix()
        if suffix in ("f32", "f64"):
            is_float = True
        if is_float:
            self.literals.append((line, self.s[start : self.i]))

    def float_body(self) -> bool:
        """Consume digits, fraction and exponent; tell if a point or exponent was seen."""
        seen = False
        self.digits()
        nxt = self.at(1)
        if self.at(0) == "." and self.at(1) != "." and not (nxt and (nxt.isalpha() or nxt == "_")):
            seen = True
            self.advance()
            self.digits()
        if self.at(0) in ("e", "E"):
            sign = 1 if self.at(1) in ("+", "-") else 0
            if self.at(1 + sign).isdigit():
                seen = True
                self.advance(1 + sign)
                self.digits()
        return seen

    def suffix(self) -> str:
        """Consume a type suffix and return it."""
        start = self.i
        while self.at(0) and self.at(0) in IDENT:
            self.advance()
        return self.s[start : self.i].lstrip("_")

    def step(self) -> None:
        """Read one token."""
        ch, two = self.at(0), self.s[self.i : self.i + 2]
        if two == "//":
            self.line_comment()
        elif two == "/*":
            self.block_comment()
        elif ch == '"':
            self.string()
        elif ch == "'":
            self.quote()
        elif ch.isdigit():
            self.number()
        elif ch in IDENT:
            self.word()
        else:
            self.advance()

    def run(self) -> None:
        """Scan the whole text."""
        while self.i < len(self.s):
            self.step()


def cut_tests(text: str) -> str:
    """Return the text before the first line that is `#[cfg(test)]`."""
    lines = text.split("\n")
    for n, line in enumerate(lines):
        if line.strip() == STOP_LINE:
            return "\n".join(lines[:n])
    return text


def value_is_exact(literal: str) -> bool:
    """Tell if the decimal value is an integer or has a power of two as denominator."""
    body = literal.replace("_", "")
    for suffix in ("f32", "f64"):
        body = body.removesuffix(suffix)
    if body.endswith("."):
        body += "0"
    den = Fraction(body).denominator
    return den & (den - 1) == 0


def parse_mark(comment: str) -> tuple[str, str] | None:
    """Return (mark name, text) when the comment starts with a mark."""
    body = comment.lstrip()
    for name in MARKS:
        for suffix in ("-begin", "-end", ""):
            head = name + suffix
            if body.startswith(head) and (
                (suffix == "-end" and body.strip() == head) or body[len(head) :].startswith(":")
            ):
                return head, body[len(head) + 1 :].strip()
    return None


def region_lines(text: str) -> dict[str, list[tuple[int, int]]]:
    """Return the line spans of each region kind (an open region runs to the end)."""
    spans: dict[str, list[tuple[int, int]]] = {"cited": [], "exact-ok": []}
    begun: dict[str, int] = {}
    total = text.count("\n") + 2
    scanner = Scanner(text)
    scanner.run()
    for line in sorted(scanner.comments):
        mark = parse_mark(scanner.comments[line])
        if mark is None or not (mark[0].endswith(("-begin", "-end"))):
            continue
        base = mark[0].removesuffix("-begin").removesuffix("-end")
        if mark[0].endswith("-begin") and mark[1]:
            begun.setdefault(base, line)
        elif mark[0].endswith("-end") and base in begun:
            spans[base].append((begun.pop(base), line))
    for base, start in begun.items():
        spans[base].append((start, total))
    return spans


def check_text(text: str, name: str) -> list[str]:
    """Return the error messages for the code of one file."""
    code = cut_tests(text)
    scanner = Scanner(code)
    scanner.run()
    problems: list[str] = []
    marked: set[int] = set()
    for line, comment in scanner.comments.items():
        mark = parse_mark(comment)
        if mark is None:
            continue
        if not mark[0].endswith("-end") and not mark[1]:
            problems.append(f"{name}:{line}: mark {mark[0]} has no text")
        elif not mark[0].endswith(("-begin", "-end")):
            marked.add(line)
    spans = region_lines(code)
    covered = {n for pairs in spans.values() for a, b in pairs for n in range(a, b + 1)}
    for line, literal in scanner.literals:
        if value_is_exact(literal) or line in marked or line in covered:
            continue
        problems.append(
            f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
        )
    return problems


def load_scope() -> list[str]:
    """Return the paths of the scope file; stop when a path is not a file."""
    paths = [p.strip() for p in Path(SCOPE).read_text(encoding="utf-8").splitlines()]
    paths = [p for p in paths if p]
    for path in paths:
        if not Path(path).is_file():
            print(f"{SCOPE}: {path} is not a file")
            sys.exit(1)
    return paths


def run_check() -> int:
    """Check each file of the scope and return the exit code."""
    problems: list[str] = []
    for path in load_scope():
        text = Path(path).read_text(encoding="utf-8")
        problems.extend(check_text(text, path))
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("check_exact_numbers: ok")
    return 0


PASSES = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    'let a = "0.1"; // 0.1 here',
    "/* a /* 0.1 */ 0.2 */ let x = 1;",
    'let r = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "let x = 1;\n#[cfg(test)]\nlet y = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '\\n'; let d = 'x'; 0.5",
]
FAILS = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1.0",
    "// cited-begin: a\n// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Check text in memory; return the exit code."""
    bad = [f"should pass: {t!r}" for t in PASSES if check_text(t, "t.rs")]
    bad += [f"should fail: {t!r}" for t in FAILS if not check_text(t, "t.rs")]
    msg = check_text("\n\n0.3333333333333333", "f.rs")
    want = "f.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if msg != [want]:
        bad.append(f"message form: {msg!r}")
    for line in bad:
        print(line)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    return self_test() if "--self-test" in argv else run_check()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
