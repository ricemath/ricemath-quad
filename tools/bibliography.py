"""Sources and methods of every public function (standard library only).

Usage: python3 -I tools/bibliography.py [--root DIR] --check | --write
Data: docs/bibliography/{works,functions}.toml, docs/methods/*.md,
docs/missing-citations.txt, docs/bibliography/first-gaps.txt. See docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

B = "https://github.com/ricemath/ricemath-quad/blob/main/"
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
SKIP_DIRS = ("generated", "simd")
PUB = re.compile(r"^(\s*)pub (?:const )?(?:unsafe )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
MARK = "<!-- bibliography-counts -->"
HEAD = "/// # References"


def slug(h: str) -> str:
    """Return the anchor that GitHub makes for a heading."""
    return re.sub(r"[^\w\- ]", "", h.strip().lower()).replace(" ", "-")


def enumerate_fns(root: Path) -> dict:
    """Map each public function name to (file, line index, indent)."""
    out = {}
    for p in sorted(root.glob("src/**/*.rs")):
        if any(d in p.parts for d in SKIP_DIRS) or p.name == "lib.rs":
            continue
        ctx = None
        for i, line in enumerate(p.read_text(encoding="utf-8").splitlines()):
            if line.startswith(("#[cfg(test)]", "mod tests")):
                break
            if line.startswith("impl"):
                m = IMPL.match(line)
                ctx = None if (" for " in line or not m) else m.group(1)
            elif line.startswith("}"):
                ctx = None
            m = PUB.match(line)
            if m and (m.group(1) == "" or (ctx and m.group(1) == "    ")):
                name = m.group(2) if m.group(1) == "" else f"{ctx}::{m.group(2)}"
                out[name] = (p, i, m.group(1))
    return out


def load(root: Path) -> tuple[dict, dict, dict, list]:
    """Read the data files."""
    d = root / "docs"
    works = tomllib.loads((d / "bibliography/works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((d / "bibliography/functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    for line in (d / "missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip():
            n, _, r = line.partition("\t")
            gaps[n] = r
    first = [
        x.strip()
        for x in (d / "bibliography/first-gaps.txt").read_text(encoding="utf-8").splitlines()
        if x.strip()
    ]
    return works, funcs, gaps, first


def headings(root: Path, method: str) -> set[str] | None:
    """Return the set of heading slugs of the file of a method link, or None."""
    f, _, _ = method.partition("#")
    p = root / f
    if not p.is_file():
        return None
    return {
        slug(m.group(1)) for m in re.finditer(r"(?m)^#+\s+(.*)$", p.read_text(encoding="utf-8"))
    }


def section(root: Path, method: str) -> str:
    """Return the text of the section of a method link."""
    f, _, a = method.partition("#")
    text = (root / f).read_text(encoding="utf-8")
    parts = re.split(r"(?m)^(?=#+\s)", text)
    for s in parts:
        m = re.match(r"#+\s+(.*)", s)
        if m and slug(m.group(1)) == a:
            return s
    return ""


def lookup(funcs: dict, name: str) -> dict | None:
    """Return the entry of a name, or the wildcard entry of its type."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.partition("::")[0] + "::*")
    return None


def is_complete(root: Path, funcs: dict, name: str, seen: tuple = ()) -> bool:
    """Return true when the register rule calls the function complete."""
    e = lookup(funcs, name)
    if e is None or name in seen:
        return False
    k = e.get("kind")
    if k == "same-as":
        return is_complete(root, funcs, e.get("of", ""), (*seen, name))
    if k in ("definition", "derived"):
        m = e.get("method", "")
        return (
            bool(m)
            and headings(root, m) is not None
            and bool(re.search(r"(?m)^(Derivation|Definition):", section(root, m)))
        )
    return any(
        r.get("read") in ("direct", "via")
        and r.get("locator", "missing") != "missing"
        and r.get("work")
        for r in e.get("refs", [])
    )


def spec_cites(root: Path) -> dict:
    """Map spec name to a list of (work, read) for citations that carry a work key."""
    out = {}
    for p in sorted((root / "spec").glob("*.yaml")):
        t = p.read_text(encoding="utf-8")
        m = re.search(r"(?m)^citations:\n(.*?)(?=^\S)", t + "\nx", re.DOTALL)
        if not m:
            continue
        for blk in re.split(r"(?m)^  - ", m.group(1))[1:]:
            w = re.search(r"(?m)^\s*work: (\S+)", blk)
            r = re.search(r"(?m)^\s*read: (\w+)", blk)
            if w and r:
                out.setdefault(p.stem, []).append((w.group(1).strip('"'), r.group(1)))
    return out


def check_works(works: dict) -> list:
    """Faults of the works table."""
    bad = []
    for key, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            bad.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        bad.extend(
            f"work {key}: write the key {f}" for f in ("authors", "title", "checked") if f not in w
        )
    return bad


def check_gaps(root: Path, fns: dict, funcs: dict, gaps: dict, first: list) -> list:
    """Faults of the gap list and of missing entries."""
    bad = []
    for n in fns:
        if lookup(funcs, n) is None and n not in gaps:
            bad.append(
                f"{n}: no entry; add it to docs/bibliography/functions.toml "
                "or to docs/missing-citations.txt"
            )
        elif lookup(funcs, n) is not None and n not in gaps and not is_complete(root, funcs, n):
            bad.append(
                f"{n}: not complete (no read source with a locator, no derivation); "
                "add it to docs/missing-citations.txt with a reason"
            )
    for n in gaps:
        if n not in first:
            bad.append(
                f"{n}: gap name is not in docs/bibliography/first-gaps.txt "
                "(the list only gets shorter)"
            )
        if n not in fns:
            bad.append(f"{n}: gap name does not exist in src/")
        elif is_complete(root, funcs, n):
            bad.append(f"{n}: complete, remove it from docs/missing-citations.txt")
    return bad


def check_ref(n: str, r: dict, works: dict) -> list:
    """Faults of one ref."""
    bad = []
    if r.get("work") not in works:
        bad.append(
            f"{n}: ref names no work ({r.get('work')}); add it to docs/bibliography/works.toml"
        )
    if r.get("read") not in READS:
        bad.append(f"{n}: read must be direct, via or none")
    if r.get("role") not in ROLES:
        bad.append(f"{n}: role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        bad.append(f"{n}: read via needs `via` = the key of the work that was read")
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") == "missing":
        bad.append(
            f"{n}: a direct or via ref needs a locator; write the page or equation that was read"
        )
    return bad


def check_entry(root: Path, fns: dict, works: dict, n: str, e: dict) -> list:
    """Faults of one entry of functions.toml."""
    bad = []
    wild = n.endswith("::*")
    if wild:
        if not any(x.startswith(n[:-1]) for x in fns):
            bad.append(f"{n}: no such type in src/")
    elif n not in fns:
        bad.append(f"{n}: name does not exist in src/")
    k = e.get("kind")
    if k not in KINDS:
        return [*bad, f"{n}: kind must be one of {sorted(KINDS)}"]
    if k == "same-as":
        if e.get("of") not in fns:
            bad.append(f"{n}: same-as needs `of` = a public function")
        return bad
    m = e.get("method")
    heads = headings(root, m) if m else None
    miss = (not wild) if not m else (heads is None or m.partition("#")[2] not in heads)
    if miss:
        bad.append(
            f"{n}: method heading is missing; "
            "write docs/methods/<module>.md#<heading> and its section"
        )
    for r in e.get("refs", []):
        bad += check_ref(n, r, works)
    return bad


def check_spec(root: Path, works: dict, funcs: dict) -> list:
    """Faults of the spec citations that carry a work key."""
    bad = []
    for n, cs in spec_cites(root).items():
        for w, rd in cs:
            reg = [
                READS[r.get("read", "none")]
                for fn, e in funcs.items()
                if fn == n
                for r in e.get("refs", [])
                if r.get("work") == w
            ]
            if w not in works:
                bad.append(f"spec/{n}.yaml: work {w} is not in the register")
            elif reg and READS.get(rd, 0) > max(reg):
                bad.append(f"spec/{n}.yaml: read {rd} says more than the register")
    return bad


def check_data(root: Path, fns: dict, reg: tuple) -> list:
    """Faults of the register data (without the generated files)."""
    works, funcs, gaps, first = reg
    bad = check_works(works) + check_gaps(root, fns, funcs, gaps, first)
    for n, e in funcs.items():
        bad += check_entry(root, fns, works, n, e)
    return bad + check_spec(root, works, funcs)


def cite(w: dict) -> str:
    """One line citation of a work."""
    s = "; ".join(w["authors"])
    y = f" ({w['year']})" if "year" in w else ""
    parts = [f"{s}{y}. {w['title']}."]
    c = w.get("container")
    if c:
        v = w.get("volume", "")
        if "issue" in w:
            v += f"({w['issue']})"
        parts.append(
            " ".join(x for x in (c, v) if x) + (f", {w['pages']}" if "pages" in w else "") + "."
        )
    if "publisher" in w:
        parts.append(w["publisher"] + ".")
    if "doi" in w:
        parts.append("doi:" + w["doi"])
    return " ".join(parts)


def read_words(r: str) -> str:
    """Return the read state in plain words."""
    return {
        "direct": "the authors of this crate read it",
        "via": "taken from another work that was read",
        "none": "nobody read it for this crate; only its publication data are known",
    }[r]


def make_bib(works: dict) -> str:
    """Return the BibTeX file."""
    t = {"paper": "article", "book": "book", "report": "techreport"}
    out = []
    for k, w in sorted(works.items()):
        f = [("author", " and ".join(w["authors"])), ("title", w["title"])]
        for src, dst in (
            ("year", "year"),
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if src in w:
                f.append((dst, str(w[src])))
        out.append(
            f"@{t.get(w['kind'], 'misc')}{{{k},\n"
            + ",\n".join(f"  {a} = {{{b}}}" for a, b in f)
            + "\n}\n"
        )
    return "\n".join(out)


def uses(funcs: dict) -> dict:
    """Map work key to a list of (function, read)."""
    u = {}
    for n, e in sorted(funcs.items()):
        for r in e.get("refs", []):
            u.setdefault(r["work"], []).append((n, r["read"], r.get("locator", "missing")))
    return u


def make_page(works: dict, funcs: dict) -> str:
    """Return the bibliography page."""
    u = uses(funcs)
    out = [
        "# Bibliography",
        "",
        (
            "Every work that a public function names, the functions that use it, and whether "
            "anybody read it for this crate. Made by `tools/bibliography.py --write`; "
            "do not edit by hand."
        ),
        "",
    ]
    for k, w in sorted(works.items()):
        out += [f"## {k}", "", cite(w), "", f"Publication data checked: {w['checked']}.", ""]
        if k in u:
            for n, rd, loc in u[k]:
                out.append(f"- `{n}`: {read_words(rd)}; locator: {loc}.")
        else:
            out.append("- No function names this work yet.")
        out.append("")
    return "\n".join(out)


def fn_lines(funcs: dict, gaps: dict, name: str, *, complete: bool) -> list:
    """Return the lines of the References part of the rustdoc of one function."""
    e = funcs[name]
    if e["kind"] == "same-as":
        gap = (
            []
            if complete
            else [f"Source gap: `{gaps.get(name, 'see docs/missing-citations.txt')}`."]
        )
        return [f"Same method as `{e['of']}`.", *gap]
    out = [f"Method: `{e['method']}`."]
    out.extend(
        f"`{r['work']}`: {r['role']}; locator `{r.get('locator', 'missing')}`; read: {r['read']}."
        for r in e.get("refs", [])
    )
    if not complete:
        out.append(f"Source gap: `{gaps.get(name, 'see docs/missing-citations.txt')}`.")
    return out


def rustdoc(text: str, edits: dict) -> str:
    """Rewrite the References part of the doc comment of each function (edits: index to lines)."""
    lines = text.split("\n")
    for i in sorted(edits, reverse=True):
        ind = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
        j = i - 1
        while j >= 0 and (lines[j].strip().startswith(("///", "#["))):
            j -= 1
        s = j + 1
        docs = [x for x in range(s, i) if lines[x].strip().startswith("///")]
        if not docs:
            continue
        h = [x for x in docs if lines[x].strip() == HEAD]
        if h:
            for x in reversed([x for x in docs if x >= h[0]]):
                del lines[x]
            docs = [x for x in docs if x < h[0]]
        while docs and lines[docs[-1]].strip() == "///":
            del lines[docs[-1]]
            docs.pop()
        last = docs[-1] if docs else s
        new = [f"{ind}///", f"{ind}{HEAD}", f"{ind}///", *[f"{ind}/// - {x}" for x in edits[i]]]
        lines[last + 1 : last + 1] = new
    return "\n".join(lines)


def expected(root: Path, fns: dict, reg: tuple) -> dict:
    """Map path to the text that --write gives for every generated file."""
    works, funcs, gaps, _ = reg
    out = {}
    out[root / "docs/bibliography/works.bib"] = make_bib(works)
    out[root / "docs/pages/bibliography.md"] = make_page(works, funcs)
    per = {}
    for n in funcs:
        if n in fns and not n.endswith("::*"):
            p, i, _ = fns[n]
            per.setdefault(p, {})[i] = fn_lines(
                funcs, gaps, n, complete=is_complete(root, funcs, n)
            )
    for p, ed in per.items():
        out[p] = rustdoc(p.read_text(encoding="utf-8"), ed)
    fp = root / "docs/pages/functions.md"
    if fp.exists():
        out[fp] = page_sources(fp.read_text(encoding="utf-8"), root, (works, funcs, gaps))
    rp = root / "README.md"
    total = len(fns)
    gap = len([g for g in gaps if g in fns])
    line = (
        f"{MARK}Sources and methods: {total - gap} of {total} public functions have a "
        "complete source and method section; the others are listed with a reason in "
        f"[docs/missing-citations.txt]({B}docs/missing-citations.txt). "
        f"The works are in the [bibliography]({B}docs/pages/bibliography.md)."
    )
    t = rp.read_text(encoding="utf-8").split("\n")
    k = [i for i, x in enumerate(t) if x.startswith(MARK)]
    for i in reversed(k):
        del t[i : i + 2]
    k = next((i - 1 for i, x in enumerate(t) if x.startswith("**[justanyone.com]")), len(t))
    t[k:k] = [line, ""]
    out[rp] = "\n".join(t)
    return out


def page_sources(text: str, root: Path, reg: tuple) -> str:
    """Put one Sources line at the end of each function section of the functions page."""
    works, funcs, gaps = reg
    parts = re.split(r"(?m)^(?=#{2,3} )", text)
    res = []
    for sec in parts:
        m = re.match(r"### (\w+)\n", sec)
        s = re.sub(r"(?m)^\*\*Sources:\*\*.*\n", "", sec)
        if m and m.group(1) in funcs:
            n = m.group(1)
            e = funcs[n]
            body = s.rstrip()
            if e["kind"] == "same-as":
                line = f"**Sources:** same method as [{e['of']}](#{e['of']})."
            else:
                names = (
                    ", ".join(sorted({works[r["work"]]["title"] for r in e.get("refs", [])}))
                    or "none"
                )
                st = (
                    "complete"
                    if is_complete(root, funcs, n)
                    else "not complete: " + gaps.get(n, "see the gap list")
                )
                line = f"**Sources:** {names} ({st}). Method: [{e['method']}]({B}{e['method']})."
            s = body + "  \n" + line + "\n" + ("\n" if s.endswith("\n\n") else "")
        res.append(s)
    return "".join(res)


def run(root: Path, *, write: bool) -> int:
    """Check or write; return the exit code."""
    fns = enumerate_fns(root)
    works, funcs, gaps, first = load(root)
    bad = check_data(root, fns, (works, funcs, gaps, first))
    if not bad:
        for p, t in expected(root, fns, (works, funcs, gaps, first)).items():
            if write:
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(t if t.endswith("\n") else t + "\n", encoding="utf-8")
            elif not p.exists() or p.read_text(encoding="utf-8").rstrip("\n") != t.rstrip("\n"):
                bad.append(
                    f"{p.relative_to(root)}: differs from the output of --write; "
                    "run python3 -I tools/bibliography.py --write"
                )
    for b in bad:
        print(f"bibliography: FAIL: {b}", file=sys.stderr)
    if not bad:
        print(f"bibliography: ok ({len(fns)} functions, {len(gaps)} gaps, {len(works)} works)")
    return 1 if bad else 0


def main() -> int:
    """Entry point."""
    a = sys.argv[1:]
    root = Path(__file__).resolve().parent.parent
    if len(a) == 3 and a[0] == "--root":
        root, a = Path(a[1]).resolve(), a[2:]
    if a == ["--check"]:
        return run(root, write=False)
    if a == ["--write"]:
        return run(root, write=True)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
