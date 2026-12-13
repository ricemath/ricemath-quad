"""Check the user pages of ricemath-quad. Standard library only. Use --self-test to test it."""

import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
B = "https://github.com/ricemath/ricemath-quad/blob/main/"
U = B + "docs/pages/under-construction.md#"


def _lang(name: str, url: str) -> str:
    return f"[{name}]({B}{url})"


def _wait(name: str, key: str) -> str:
    return f"[{name} (under construction)]({U}{key})"


LANGUAGES = "**Languages:** " + " | ".join(
    [
        _lang("Rust", "README.md"),
        _lang("Go", "go/README.md"),
        _lang("Python", "python/README.md"),
        _lang("JavaScript and TypeScript", "wasm/js/README.md"),
        _lang("C", "docs/c-api.md"),
        _wait("R", "r"),
        _lang("Perl", "docs/perl.md"),
        _wait("Java", "java"),
        _wait("Ada", "ada"),
        _wait("Kotlin", "kotlin"),
        _wait("Fortran", "fortran"),
        _wait("MATLAB and Octave", "matlab"),
        _wait("C# and .NET", "csharp"),
        _lang("Excel", "docs/excel.md"),
        _wait("PHP", "php"),
        _wait("Swift", "swift"),
        _wait("Visual Basic", "vb"),
    ]
)

FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    f"{MARK}"
)

BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
NO_NOTES = ("functions.md", "under-construction.md")
LABELS = ["**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", re.DOTALL)


def norm(name: str) -> str:
    """Lower-case the name and drop every character that is not a letter or a digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib: str) -> list[str]:
    """Return the lower-case names that `pub use` puts at the crate root."""
    names: list[str] = []
    for stmt in re.findall(r"pub use [^;]*;", lib):
        found = re.findall(r"\b([a-z][a-z0-9_]*)\b", stmt.split("::", 1)[-1])
        names += [n for n in found if n not in ("pub", "use", "crate", "self")]
    return sorted(set(names))


def sections(text: str) -> dict[str, tuple[str, str]]:
    """Map the normalised header name to (header text, body) for each header."""
    found: dict[str, tuple[str, str]] = {}
    parts = re.split(r"(?m)^(#{2,6}) +(.*)$", text)
    for i in range(1, len(parts) - 2, 3):
        found.setdefault(norm(parts[i + 1]), (parts[i + 1], parts[i + 2]))
    return found


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section body, or None."""
    m = PLAIN.search(body)
    return " ".join(m.group(1).split()) if m else None


def find(secs: dict[str, tuple[str, str]], fname: str) -> str | None:
    """Return the body of the section of a function. Go may add a New prefix."""
    key = norm(fname)
    for k in (key, "new" + key):
        if k in secs:
            return secs[k][1]
    for k, (head, body) in secs.items():
        if "::" in head and k.endswith(key):
            return body
    return None


def check_functions(text: str, funcs: list[str]) -> list[str]:
    """Check that each function has a section with every part."""
    secs, faults = sections(text), []
    for f in funcs:
        body = find(secs, f)
        if body is None:
            faults.append(f"no ### header for function {f}")
            continue
        if not plain(body):
            faults.append(f"function {f} has no In plain words paragraph")
        faults += [f"function {f} lacks {x}" for x in LABELS if x not in body]
    return faults


def check_docs(text: str, funcs: list[str], ref: dict[str, str | None]) -> list[str]:
    """Check the functions that a language page documents and the ones it leaves out."""
    secs, faults, seen = sections(text), [], 0
    skipped = " ".join(re.findall(r"(?m)^Not in this language: (.*)$", text))
    omitted = {norm(x) for x in re.split(r"[,\s]+", skipped) if x}
    omitted |= {"new" + x for x in omitted}
    for f in funcs:
        body = find(secs, f)
        if body is None:
            continue
        seen += 1
        if plain(body) != ref.get(f):
            faults.append(f"function {f}: In plain words differs from functions.md")
    if seen:
        faults += [
            f"function {f} is neither documented nor in Not in this language"
            for f in funcs
            if find(secs, f) is None and norm(f) not in omitted
        ]
    return faults


def check_page(
    name: str, text: str, funcs: list[str], ref: dict[str, str | None]
) -> list[str]:
    """Return the faults of one page; ref maps a function to its exact plain paragraph."""
    if MARK not in text:
        return []
    faults = []
    base = name.rsplit("/", 1)[-1]
    if LANGUAGES not in text:
        faults.append("the Languages line is missing")
    if FOOTER not in text:
        faults.append("the footer text is missing")
    if base not in NO_NOTES and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    head = text.split("\n## Technical notes", 1)[0]
    faults += [f"banned text: {b}" for b in BANNED if b in head]
    if base == "functions.md":
        return faults + check_functions(text, funcs)
    return faults + check_docs(text, funcs, ref)


def reference(text: str, funcs: list[str]) -> dict[str, str | None]:
    """Return the exact In plain words paragraph of each function."""
    secs = sections(text)
    return {f: plain(find(secs, f) or "") for f in funcs}


def run() -> int:
    """Check every user page of the repository. Return the exit code."""
    funcs = root_functions(Path("src/lib.rs").read_text(encoding="utf-8"))
    ref = reference(Path("docs/pages/functions.md").read_text(encoding="utf-8"), funcs)
    paths = sorted({str(q) for pat in PAGES for q in Path().glob(pat)})
    bad = []
    for path in paths:
        text = Path(path).read_text(encoding="utf-8")
        bad += [f"{path}: {x}" for x in check_page(path, text, funcs, ref)]
    for line in bad:
        print("check_pages: FAIL:", line, file=sys.stderr)
    if not bad:
        print(f"check_pages: ok ({len(paths)} pages, {len(funcs)} functions)")
    return 1 if bad else 0


def self_test() -> int:
    """Run each fault case and one good case. Return the exit code."""
    funcs = ["alpha_beta", "gamma"]
    fn = (
        "{h} {n}\n\n**In plain words:** {p}\n\n**Inputs:** x\n\n**Result:** y\n\n"
        "**It fails when:** z\n\n**Method:** m\n\n"
    )
    fpage = (
        f"# t\n\n{LANGUAGES}\n\n"
        + fn.format(h="###", n="alpha_beta", p="Tells a thing.")
        + fn.format(h="###", n="gamma", p="Tells more.")
        + FOOTER
        + "\n"
    )
    ref = reference(fpage, funcs)
    good = (
        f"# p\n\n{LANGUAGES}\n\n## Release notes\n\nx\n\n"
        + fn.format(h="###", n="AlphaBeta", p="Tells a thing.")
        + fn.format(h="###", n="NewGamma", p="Tells more.")
        + FOOTER
        + "\n"
    )
    cases = [
        ("good functions page", "functions.md", fpage, False),
        ("good page", "x.md", good, False),
        ("no marker is skipped", "x.md", good.replace(MARK, "") + "fixture", False),
        (
            "missing function section",
            "functions.md",
            fpage.replace("### gamma", "### other"),
            True,
        ),
        (
            "missing plain words",
            "functions.md",
            fpage.replace("**In plain words:** Tells more.", ""),
            True,
        ),
        (
            "changed plain words",
            "x.md",
            good.replace("Tells a thing.", "Tells it."),
            True,
        ),
        ("missing footer", "x.md", good.replace("is the home page", "is home"), True),
        (
            "missing languages",
            "x.md",
            good.replace("**Languages:**", "**Tongues:**"),
            True,
        ),
        (
            "missing release notes",
            "x.md",
            good.replace("## Release notes", "## Notes"),
            True,
        ),
        ("banned text", "x.md", good.replace("\nx\n", "\nsee PLAN.md\n"), True),
        (
            "banned text in technical notes",
            "x.md",
            good + "## Technical notes\n\nmutants\n",
            False,
        ),
        ("omitted function", "x.md", good.replace("NewGamma", "Q"), True),
        (
            "omission declared",
            "x.md",
            good.replace("NewGamma", "Q") + "Not in this language: gamma\n",
            False,
        ),
    ]
    fails = 0
    for label, name, text, expect in cases:
        got = bool(check_page(name, text, funcs, ref))
        if got != expect:
            fails += 1
            print(f"self-test FAIL: {label}", file=sys.stderr)
    print("check_pages self-test:", "FAIL" if fails else "ok")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else run())
