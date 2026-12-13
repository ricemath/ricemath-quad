#!/usr/bin/env python3
"""Check the user pages of ricemath-quad. Standard library only. Use --self-test to test it."""
import glob
import re
import sys

MARK = "<!-- user-page -->"
B = "https://github.com/ricemath/ricemath-quad/blob/main/"
U = B + "docs/pages/under-construction.md#"


def _lang(name, url, building=False):
    if building:
        return f"[{name} (under construction)]({U}{url})"
    return f"[{name}]({B}{url})"


LANGUAGES = "**Languages:** " + " | ".join([
    _lang("Rust", "README.md"), _lang("Go", "go/README.md"),
    _lang("Python", "python/README.md"),
    _lang("JavaScript and TypeScript", "wasm/js/README.md"),
    _lang("C", "docs/c-api.md"), _lang("R", "r", True), _lang("Perl", "docs/perl.md"),
    _lang("Java", "java", True), _lang("Ada", "ada", True), _lang("Kotlin", "kotlin", True),
    _lang("Fortran", "fortran", True), _lang("MATLAB and Octave", "matlab", True),
    _lang("C# and .NET", "csharp", True), _lang("Excel", "docs/excel.md"),
    _lang("PHP", "php", True), _lang("Swift", "swift", True),
    _lang("Visual Basic", "vb", True)])

FOOTER = f"""---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.

{MARK}"""

BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
NO_NOTES = ("functions.md", "under-construction.md")
LABELS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib):
    """Lower-case names that `pub use` puts at the crate root."""
    names = []
    for stmt in re.findall(r"pub use [^;]*;", lib):
        names += [n for n in re.findall(r"\b([a-z][a-z0-9_]*)\b", stmt.split("::", 1)[-1])
                  if n not in ("pub", "use", "crate", "self")]
    return sorted(set(names))


def sections(text):
    """Map the normalised header name to (header text, body) for each header."""
    found, parts = {}, re.split(r"(?m)^(#{2,6}) +(.*)$", text)
    for i in range(1, len(parts) - 2, 3):
        found.setdefault(norm(parts[i + 1]), (parts[i + 1], parts[i + 2]))
    return found


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def find(secs, fname):
    key = norm(fname)
    for k in (key, "new" + key):
        if k in secs:
            return secs[k][1]
    for k, v in secs.items():
        if k.endswith("new" + key) or k.endswith(key) and "::" in v[0]:
            return v[1]
    return None


def check_functions(text, funcs):
    secs, faults = sections(text), []
    for f in funcs:
        body = find(secs, f)
        if body is None:
            faults.append(f"no ### header for function {f}")
            continue
        if not plain(body):
            faults.append(f"function {f} has no In plain words paragraph")
        faults += [f"function {f} lacks {x}" for x in LABELS[1:] if x not in body]
    return faults


def check_page(name, text, funcs, ref):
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
    secs, seen = sections(text), 0
    skipped = " ".join(re.findall(r"(?m)^Not in this language: (.*)$", text))
    omitted = {norm(x) for x in re.split(r"[,\s]+", skipped) if x}
    for f in funcs:
        body = find(secs, f)
        if body is None:
            continue
        seen += 1
        if plain(body) != ref.get(f):
            faults.append(f"function {f}: In plain words differs from functions.md")
    if seen:
        for f in funcs:
            if find(secs, f) is None and norm(f) not in omitted and "new" + norm(f) not in omitted:
                faults.append(f"function {f} is neither documented nor in Not in this language")
    return faults


def reference(text, funcs):
    secs = sections(text)
    return {f: plain(find(secs, f) or "") for f in funcs}


def run():
    funcs = root_functions(open("src/lib.rs", encoding="utf-8").read())
    ftext = open("docs/pages/functions.md", encoding="utf-8").read()
    ref, bad = reference(ftext, funcs), []
    seen = set()
    for pattern in PAGES:
        for path in sorted(glob.glob(pattern)):
            if path in seen:
                continue
            seen.add(path)
            text = open(path, encoding="utf-8").read()
            bad += [f"{path}: {x}" for x in check_page(path, text, funcs, ref)]
    for line in bad:
        print("check_pages: FAIL:", line, file=sys.stderr)
    if not bad:
        print(f"check_pages: ok ({len(seen)} pages, {len(funcs)} functions)")
    return 1 if bad else 0


def self_test():
    funcs = ["alpha_beta", "gamma"]
    fn = "{h} {n}\n\n**In plain words:** {p}\n\n**Inputs:** x\n\n**Result:** y\n\n**It fails when:** z\n\n**Method:** m\n\n"
    fpage = f"# t\n\n{LANGUAGES}\n\n" + fn.format(h="###", n="alpha_beta", p="Tells a thing.") \
        + fn.format(h="###", n="gamma", p="Tells more.") + FOOTER + "\n"
    ref = reference(fpage, funcs)
    good = f"# p\n\n{LANGUAGES}\n\n## Release notes\n\nx\n\n" \
        + fn.format(h="###", n="AlphaBeta", p="Tells a thing.") \
        + fn.format(h="###", n="NewGamma", p="Tells more.") + FOOTER + "\n"
    cases = [
        ("good functions page", "functions.md", fpage, False),
        ("good page", "x.md", good, False),
        ("no marker is skipped", "x.md", good.replace(MARK, "") + "fixture", False),
        ("missing function section", "functions.md", fpage.replace("### gamma", "### other"), True),
        ("missing plain words", "functions.md", fpage.replace("**In plain words:** Tells more.", ""), True),
        ("changed plain words", "x.md", good.replace("Tells a thing.", "Tells it."), True),
        ("missing footer", "x.md", good.replace("is the home page", "is home"), True),
        ("missing languages", "x.md", good.replace("**Languages:**", "**Tongues:**"), True),
        ("missing release notes", "x.md", good.replace("## Release notes", "## Notes"), True),
        ("banned text", "x.md", good.replace("\nx\n", "\nsee PLAN.md\n"), True),
        ("banned text in technical notes", "x.md", good + "## Technical notes\n\nmutants\n", False),
        ("omitted function", "x.md", good.replace("NewGamma", "Q"), True),
        ("omission declared", "x.md", good.replace("NewGamma", "Q") + "Not in this language: gamma\n", False),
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
