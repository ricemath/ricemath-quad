"""Check the user pages of ricemath-quad. Standard library only. Use --self-test."""

import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
B = "https://github.com/ricemath/ricemath-quad/blob/main/"


def _lang(name: str, url: str) -> str:
    return f"[{name}]({B}{url})"


def _wait(name: str, key: str) -> str:
    return f"[{name} (under construction)]({B}docs/pages/under-construction.md#{key})"


LANGUAGES = "**Languages:** " + " | ".join(
    [_lang("Rust", "README.md"), _lang("Go", "go/README.md"), _lang("Python", "python/README.md"),
     _lang("JavaScript and TypeScript", "wasm/js/README.md"), _lang("C", "docs/c-api.md"),
     _lang("R", "r/README.md"), _lang("Perl", "docs/perl.md"),
     _lang("COBOL", "cobol/README.md"),
     _lang("Java", "java/README.md"),
     _lang("Ada", "docs/ada.md"), _lang("Kotlin", "kotlin/README.md"),
     _lang("Fortran", "fortran/README.md"),
     _lang("MATLAB and Octave", "docs/matlab.md"),
     _lang("C# and .NET", "csharp/README.md"), _lang("Excel", "docs/excel.md"),
     _lang("PHP", "php/README.md"),
     _lang("Swift", "swift/README.md"), _lang("Visual Basic", "vb/README.md")]
)  # fmt: skip
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    f"{MARK}"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]  # fmt: skip
PAGES = ["java/README.md", "kotlin/README.md", "php/README.md", "csharp/README.md",
         "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
         "cobol/README.md", "fortran/README.md", "swift/README.md", "vb/README.md",
         "docs/*.md", "docs/pages/*.md"]
NO_NOTES = ("functions.md", "under-construction.md")
LABELS = ["**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PLAIN = re.compile(
    r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\n\*\*|\Z)", re.DOTALL
)


# Functions that only the Rust crate has so far; each binding task removes its names here.
RUST_ONLY = {"ooura_sin", "ooura_cos", "filon_sin", "filon_cos"}
# Functions that are not at the crate root. The pages of C, COBOL and Ada must give each of
# them a section, or name it on the line "Not in this language".
STRICT_EXTRA = ["ooura_sin", "ooura_cos", "filon_sin", "filon_cos", "cubature",
                "triangle_sym2", "tetrahedron_sym2", "triangle_gauss",
                "tetrahedron_gauss"]  # fmt: skip
STRICT_PAGES = ("docs/c-api.md", "cobol/README.md", "docs/ada.md")


def norm(name: str) -> str:
    """Lower-case name without symbols."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib: str) -> list[str]:
    """Names that `pub use` puts at the crate root, lower case."""
    names = set()
    for stmt in re.findall(r"pub use [^;]*;", lib):
        names |= set(re.findall(r"\b([a-z][a-z0-9_]*)\b", stmt.rpartition("::")[2]))
    return sorted(names - {"pub", "use", "crate", "self"})


def sections(text: str) -> dict[str, str]:
    """Map each header name to its body."""
    parts = re.split(r"(?m)^#{2,6} +(.*)$", text)
    return {norm(parts[i]): parts[i + 1] for i in range(len(parts) - 2, 0, -2)}


def plain(body: str | None) -> str | None:
    """Return the In plain words paragraph."""
    m = PLAIN.search(body or "")
    return " ".join(m.group(1).split()) if m else None


def find(secs: dict[str, str], f: str) -> str | None:
    """Return the body of the section of function f."""
    return secs.get(norm(f), secs.get("new" + norm(f)))


def check_page(name: str, text: str, funcs: list[str], ref: dict) -> list[str]:
    """Faults of one page; ref maps a function to its exact plain paragraph."""
    if MARK not in text:
        return []
    base, secs = name.rsplit("/", 1)[-1], sections(text)
    bad = [
        m
        for m, ok in (
            (
                "the Languages line is missing",
                LANGUAGES in text,
            ),
            ("the footer text is missing", FOOTER in text),
            (
                "## Release notes is missing",
                base in NO_NOTES or "## Release notes" in text,
            ),
        )
        if not ok
    ]
    bad += [
        f"banned text: {b}"
        for b in BANNED
        if b in text.split("\n## Technical notes", 1)[0]
    ]
    omit = {
        norm(x)
        for x in re.split(
            r"[,\s]+", " ".join(re.findall(r"(?m)^Not in this language: (.*)$", text))
        )
        if x
    }
    for f in funcs:
        body = find(secs, f)
        if body is None:
            if base == "functions.md" or (
                any(find(secs, g) for g in funcs) and norm(f) not in omit
            ):
                bad.append(f"function {f} has no section")
        elif plain(body) is None or (base != "functions.md" and plain(body) != ref[f]):
            bad.append(
                f"function {f}: In plain words missing or differs from functions.md"
            )
        elif base == "functions.md":
            bad += [f"function {f} lacks {x}" for x in LABELS if x not in body]
    return bad


def run() -> int:
    """Check every user page."""
    funcs = root_functions(Path("src/lib.rs").read_text(encoding="utf-8"))
    every = funcs + [f for f in STRICT_EXTRA if f not in funcs]
    secs = sections(Path("docs/pages/functions.md").read_text(encoding="utf-8"))
    ref = {f: plain(find(secs, f)) for f in every}
    paths = sorted({str(q) for pat in PAGES for q in Path().glob(pat)})
    bad = [
        f"{p}: {x}"
        for p in paths
        for x in check_page(
            p,
            Path(p).read_text(encoding="utf-8"),
            every
            if p.endswith("pages/functions.md") or p in STRICT_PAGES
            else [f for f in funcs if f not in RUST_ONLY],
            ref,
        )
    ]
    sys.stderr.writelines(f"check_pages: FAIL: {line}\n" for line in bad)
    if not bad:
        print(f"check_pages: ok ({len(paths)} pages, {len(funcs)} functions)")
    return 1 if bad else 0


def self_test() -> int:
    """Run each fault case."""
    funcs = ["alpha_beta", "gamma"]
    fn = ("### {n}\n**In plain words:** {p}\n**Inputs:** x\n\n**Result:** y\n"
          "**It fails when:** z\n**Method:** m\n")  # fmt: skip
    top = f"# t\n{LANGUAGES}\n"

    def mk(a: str, b: str, mid: str = "") -> str:
        """Build a page."""
        return (
            top
            + mid
            + fn.format(n=a, p="Tells a.")
            + fn.format(n=b, p="Tells b.")
            + FOOTER
        )

    fpage = mk("alpha_beta", "gamma")
    ref = {"alpha_beta": "Tells a.", "gamma": "Tells b."}
    good = mk("AlphaBeta", "NewGamma", "## Release notes\nx\n")
    cases = [  # (name, page, text edit, expect fault)
        ("functions.md", fpage, "", False),
        ("x.md", good, "", False),
        ("matlab.md", good, "", False),
        ("x.md", good, ("<!-- user-page -->", "fixture"), False),
        ("functions.md", fpage, ("### gamma", "### other"), True),
        ("functions.md", fpage, ("**In plain words:** Tells b.", ""), True),
        ("x.md", good, ("Tells a.", "Tells it."), True),
        ("x.md", good, ("is the home page", "is home"), True),
        ("x.md", good, ("**Languages:**", "**Tongues:**"), True),
        ("x.md", good, ("## Release notes", "## Notes"), True),
        ("x.md", good, ("\nx\n", "\nsee PLAN.md\n"), True),
        ("x.md", good + "\n## Technical notes\nmutants\n", "", False),
        ("x.md", good, ("NewGamma", "Q"), True),
        (  # a function with no section and not on the line is a fault
            "docs/c-api.md",
            good.replace("NewGamma", "Q"),
            "",
            True,
        ),
        (  # the line may list names with commas and backticks
            "docs/c-api.md",
            good.replace("NewGamma", "Q") + "\nNot in this language: `gamma`, `delta`.",
            "",
            False,
        ),
        (
            "x.md",
            good.replace("NewGamma", "Q") + "\nNot in this language: gamma",
            "",
            False,
        ),
    ]
    bad = [
        i
        for i, (n, t, e, want) in enumerate(cases)
        if bool(check_page(n, t.replace(*e) if e else t, funcs, ref)) != want
    ]
    sys.stderr.writelines(f"self-test FAIL: case {i}\n" for i in bad)
    print("check_pages self-test:", "FAIL" if bad else "ok")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else run())
