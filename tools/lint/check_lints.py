"""Lint standard v1 check: stdlib only, run as python3 -I tools/lint/check_lints.py."""

import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections import Counter
from pathlib import Path

SKIP = {"target", ".git", "node_modules"}
G = {"level": "deny", "priority": -1}
RUST_DENY = [
    "missing_docs", "missing_debug_implementations", "unreachable_pub", "trivial_casts",
    "trivial_numeric_casts", "unused_qualifications", "unsafe_op_in_unsafe_fn",
]
CLIPPY_DENY = [
    "allow_attributes", "allow_attributes_without_reason", "cognitive_complexity", "dbg_macro",
    "expect_used", "float_cmp_const", "indexing_slicing", "lossy_float_literal",
    "multiple_unsafe_ops_per_block", "panic", "print_stderr", "print_stdout",
    "std_instead_of_core", "todo", "undocumented_unsafe_blocks", "unimplemented", "unreachable",
    "unwrap_used",
]
RUST_TABLE = [("rust_2018_idioms", G), *[(n, "deny") for n in RUST_DENY]]
CLIPPY_TABLE = [("all", G), ("pedantic", G), ("many_single_char_names", "allow"),
                *[(n, "deny") for n in CLIPPY_DENY]]
RULES = {"rust": RUST_TABLE, "clippy": CLIPPY_TABLE}

RUFF_IGNORE = ("D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004",
               "CPY001", "INP001", "S101", "T201")
TIDY_OFF = (
    "bugprone-easily-swappable-parameters", "readability-identifier-length",
    "readability-magic-numbers", "readability-math-missing-parentheses",
    "readability-uppercase-literal-suffix", "cert-err33-c",
    "clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling",
)
TIDY_CHECKS = ("-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,"
               + ",".join("-" + c for c in TIDY_OFF))
TEXTS = {
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": 'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ['
    + ", ".join(f'"{c}"' for c in RUFF_IGNORE) + "]\n",
    "tools/lint/clang-tidy.yaml": f"""Checks: '{TIDY_CHECKS}'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}
TSCONFIG = {
    "strict": True, "allowJs": True, "checkJs": True, "noEmit": True, "noUnusedLocals": True,
    "noUnusedParameters": True, "noImplicitReturns": True, "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True, "noImplicitOverride": True, "target": "es2022",
    "lib": ["es2022", "dom"], "module": "nodenext", "moduleResolution": "nodenext", "types": [],
}
WORKSPACE_TOMLS = ["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml"]
ALLOW_RE = re.compile(r"#!?\[(?:cfg_attr\([^\]]*?,\s*)?allow\s*\(")
EXPECT_RE = re.compile(r"#!?\[(?:cfg_attr\([^\]]*?,\s*)?expect\s*\(([^\]]*)\]", re.DOTALL)
MARKERS = ("NOLINTNEXTLINE", "NOLINT", "cppcheck-suppress", "//nolint:")
OTHER = (".c", ".h", ".js", ".mjs", ".go", ".cpp")
FAULT = "check_lints: {}: {}"
UNSAFE_POLICY = ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
                 '#![cfg_attr(feature = "simd", deny(unsafe_code))]')
SIMD_GATE = '#[cfg(feature = "simd")]'
SIGNIF = r"[A-Za-z_][A-Za-z0-9_:]*"
NORM = re.compile(r"(?m)^[ \t]*(?:#.*)?\n|[ \t]+$")


def files(root: Path, suffixes: tuple[str, ...]) -> list[Path]:
    """List files with a suffix, skipping target, .git and node_modules."""
    return [
        p for p in sorted(root.rglob("*"))
        if p.suffix in suffixes and p.is_file() and not SKIP & set(p.relative_to(root).parts)
    ]


def config_faults(root: Path) -> list[str]:
    """R1 and R2: workspace tables, lints tables, config texts, tsconfig."""
    tsc = "tools/lint/tsconfig.lint.json"
    rels = [*WORKSPACE_TOMLS, "src/lib.rs", tsc, *TEXTS]
    raw = {r: (root / r).read_text(encoding="utf-8") if (root / r).is_file() else None
           for r in rels}
    out = [FAULT.format(r, "missing file") for r, t in raw.items() if t is None]
    text = {r: t or "" for r, t in raw.items()}
    try:
        data = {r: tomllib.loads(text[r]) for r in WORKSPACE_TOMLS}
        opts = json.loads(text[tsc] or "{}").get("compilerOptions")
    except (tomllib.TOMLDecodeError, json.JSONDecodeError):
        data, opts = {}, None
    lints = data.get("Cargo.toml", {}).get("workspace", {}).get("lints", {})
    out += [FAULT.format("Cargo.toml", f"[workspace.lints.{k}] differs from the standard")
            for k, table in RULES.items() if list(lints.get(k, {}).items()) != table]
    out += [FAULT.format(r, "[lints] workspace = true missing or [lints.*] present")
            for r in WORKSPACE_TOMLS if data.get(r, {}).get("lints") != {"workspace": True}]
    out += [FAULT.format(r, "differs from the standard text") for r in TEXTS
            if NORM.sub("", text[r] + "\n") != NORM.sub("", TEXTS[r] + "\n")]
    unsafe_expects = [(p, m) for p in files(root / "src", (".rs",))
                      for m in EXPECT_RE.finditer(p.read_text(encoding="utf-8"))
                      if re.search(r"\bunsafe_code\b", m.group(1).split("reason")[0])]
    lib = text["src/lib.rs"]
    simd_only = (len(unsafe_expects) == 1 and unsafe_expects[0][0] == root / "src/lib.rs"
                 and lib[:unsafe_expects[0][1].start()].endswith(SIMD_GATE + "\n")
                 and re.match(r"\s*mod simd;", lib[unsafe_expects[0][1].end():]))
    policy = re.findall(r"^#!\[[^\n]*\bunsafe_code\b[^\n]*\]$", lib, re.MULTILINE)
    out += [FAULT.format("src/lib.rs",
                         "unsafe policy must forbid by default with one gated SIMD expect")
            for _ in range(1) if policy != list(UNSAFE_POLICY) or not simd_only]
    out += [FAULT.format(tsc, "compilerOptions differ") for _ in range(1) if opts != TSCONFIG]
    return out


def source_faults(root: Path) -> list[str]:
    """R3: no allow attribute, expect with reason, no ruff suppression comment."""
    out = []
    for path in files(root, (".rs",)):
        rel, text = path.relative_to(root).as_posix(), path.read_text(encoding="utf-8")
        out += [FAULT.format(rel, f"allow( lint attribute at offset {m.start()}")
                for m in ALLOW_RE.finditer(text)]
        out += [FAULT.format(rel, f"expect attribute without reason at offset {m.start()}")
                for m in EXPECT_RE.finditer(text) if 'reason = "' not in m.group(1)]
    out += [FAULT.format(p.relative_to(root).as_posix(), "suppression comment of ruff found")
            for p in files(root, (".py",))
            if "oracle" not in p.parts and "# no" + "qa" in p.read_text(encoding="utf-8")]
    return out


def baseline_faults(root: Path) -> tuple[list[str], int]:
    """R4: per file counts of exceptions equal tools/lint/baseline.txt."""
    found: Counter = Counter()
    for path in files(root, (".rs", *OTHER)):
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8", errors="replace")
        if path.suffix == ".rs":
            heads = (re.split(r"\breason\b", m.group(1))[0] for m in EXPECT_RE.finditer(text))
            found[rel] += sum(len(re.findall(SIGNIF, h)) for h in heads)
        else:
            found[rel] += sum(any(k in line for k in MARKERS) for line in text.splitlines())
    bpath = root / "tools/lint/baseline.txt"
    lines = bpath.read_text(encoding="utf-8").splitlines() if bpath.is_file() else []
    rows = [x.rpartition(" ") for x in lines if x.strip() and not x.startswith("#")]
    base = Counter({name: int(num) for name, _, num in rows})
    out = [] if bpath.is_file() else [FAULT.format("tools/lint/baseline.txt", "missing file")]
    out += [FAULT.format(n, f"{found[n]} exceptions found, baseline has {base[n]}")
            for n in sorted(set(base) | set(found)) if base[n] != found[n]]
    return out, sum(base.values())


def ruff_faults(root: Path) -> list[str]:
    """R5: ruff findings equal the pairs of ruff-baseline.toml."""
    rel = "tools/lint/ruff-baseline.toml"
    path = root / rel
    if not path.is_file():
        return [FAULT.format(rel, "missing file")]
    try:
        cfg = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError:
        cfg = {}
    ignores = cfg.get("lint", {}).get("extend-per-file-ignores", {})
    if cfg != {"extend": "ruff.toml", "lint": {"extend-per-file-ignores": ignores}}:
        return [FAULT.format(rel, "only extend and per-file ignores allowed")]
    if shutil.which("ruff") is None:
        return []
    run = subprocess.run(
        ["/usr/bin/env", "ruff", "check", "--no-cache", "--config", "tools/lint/ruff.toml",
         "--output-format", "json", "tools", "tests"],
        cwd=root, capture_output=True, text=True, check=False)
    items = json.loads(run.stdout or "[]")
    found = {(Path(i["filename"]).resolve().relative_to(root.resolve()).as_posix(), i["code"])
             for i in items}
    listed = {(f, c) for f, codes in ignores.items() for c in codes}
    return [FAULT.format(rel, f"ruff finds {f} {c}, baseline differs")
            for f, c in sorted(found ^ listed)]


def check(root: Path) -> tuple[list[str], int]:
    """Return faults and the number of baseline exceptions."""
    base_faults, total = baseline_faults(root)
    return [*config_faults(root), *source_faults(root), *base_faults, *ruff_faults(root)], total


def self_test(root: Path) -> int:
    """Check a temporary copy, then reject lint and unsafe-policy regressions."""
    ignore = shutil.ignore_patterns("target", ".git", "node_modules")
    cases = [
        ("allow", "src/lib.rs", lambda t: t + "\n#[allow(dead_code)]\nfn x() {}\n"),
        ("pedantic", "Cargo.toml",
         lambda t: t.replace("pedantic = { level", 'pedantic = "warn" # { level')),
        ("expect", "src/lib.rs",
         lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn y() {}\n'),
        ("unsafe", "src/batch.rs",
         lambda t: t + '\n#[expect(unsafe_code, reason = "x")]\nfn z() {}\n'),
        ("unsafe-old-policy", "src/lib.rs",
         lambda t: t.replace("\n".join(UNSAFE_POLICY), "#![deny(unsafe_code)]")),
        ("unsafe-ungated", "src/lib.rs", lambda t: t.replace(SIMD_GATE + "\n", "")),
        ("unsafe-missing-deny", "src/lib.rs", lambda t: t.replace(UNSAFE_POLICY[1], "")),
        ("unsafe-wrong-feature", "src/lib.rs",
         lambda t: t.replace(SIMD_GATE, '#[cfg(feature = "std")]')),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        good = Path(tmp) / "good"
        shutil.copytree(root, good, ignore=ignore)
        if check(good)[0]:
            print("check_lints: self-test: clean copy fails")
            return 1
        for name, rel, edit in cases:
            bad = Path(tmp) / name
            shutil.copytree(good, bad)
            target = bad / rel
            target.write_text(edit(target.read_text(encoding="utf-8")), encoding="utf-8")
            if not check(bad)[0] or (name.startswith("unsafe") and not config_faults(bad)):
                print(f"check_lints: self-test: {name} case passes")
                return 1
    print("lint standard v1 self-test: ok")
    return 0


def main() -> int:
    """Run the check or the self-test."""
    root = Path(__file__).resolve().parent.parent.parent
    if "--self-test" in sys.argv[1:]:
        return self_test(root)
    faults, total = check(root)
    print("\n".join(faults) if faults else f"lint standard v1: ok, {total} baseline exceptions")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
