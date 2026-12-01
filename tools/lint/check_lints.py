"""Lint standard v1 check: stdlib only, run as python3 -I tools/lint/check_lints.py."""

import json
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

SKIP = {"target", ".git", "node_modules"}
G = '{ level = "deny", priority = -1 }'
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
RUST_TABLE = ["[workspace.lints.rust]", f"rust_2018_idioms = {G}"] + [
    f'{n} = "deny"' for n in RUST_DENY
]
CLIPPY_TABLE = ["[workspace.lints.clippy]", f"all = {G}", f"pedantic = {G}",
                'many_single_char_names = "allow"'] + [f'{n} = "deny"' for n in CLIPPY_DENY]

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
    "tools/lint/ruff.toml": """line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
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
ALLOW_RE = re.compile(r"\ballow\s*\(")
EXPECT_RE = re.compile(r"#!?\[(?:cfg_attr\([^\]]*?,\s*)?expect\s*\(([^\]]*)\]", re.S)
MARKERS = ("NOLINTNEXTLINE", "NOLINT", "cppcheck-suppress", "//nolint:")


def files(root: Path, suffixes: tuple[str, ...]) -> list[Path]:
    """List files with a suffix, skipping target, .git and node_modules."""
    out = []
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root)
        if SKIP & set(rel.parts) or not path.is_file():
            continue
        if path.suffix in suffixes:
            out.append(path)
    return out


def norm(text: str) -> list[str]:
    """Lines without blank and comment lines."""
    return [x.rstrip() for x in text.splitlines() if x.strip() and not x.lstrip().startswith("#")]


def table_lines(text: str, header: str) -> list[str]:
    """Lines of one TOML table, up to the next header."""
    lines = text.splitlines()
    if header not in lines:
        return []
    out = [header]
    for line in lines[lines.index(header) + 1:]:
        if line.startswith("["):
            break
        if line.strip():
            out.append(line.rstrip())
    return out


def lint_names(body: str) -> list[str]:
    """Lint names of an expect attribute body, before reason."""
    head = re.split(r"\breason\b", body)[0]
    return re.findall(r"[A-Za-z_][A-Za-z0-9_:]*", head)


def counts(root: Path) -> Counter:
    """Count baseline exceptions per file."""
    found: Counter = Counter()
    for path in files(root, (".rs",)):
        text = path.read_text(encoding="utf-8")
        n = sum(len(lint_names(m.group(1))) for m in EXPECT_RE.finditer(text))
        if n:
            found[path.relative_to(root).as_posix()] += n
    for path in files(root, (".c", ".h", ".js", ".mjs", ".go", ".cpp")):
        text = path.read_text(encoding="utf-8", errors="replace")
        rel = path.relative_to(root).as_posix()
        for line in text.splitlines():
            for marker in MARKERS:
                if marker in line:
                    found[rel] += 1
                    break
    return found


def check(root: Path) -> tuple[list[str], int]:
    """Return faults and the number of baseline exceptions."""
    faults: list[str] = []

    def fault(path: str, text: str) -> None:
        faults.append(f"check_lints: {path}: {text}")

    def read(rel: str) -> str:
        p = root / rel
        if not p.is_file():
            fault(rel, "missing file")
            return ""
        return p.read_text(encoding="utf-8")

    cargo = read("Cargo.toml")
    for table in (RUST_TABLE, CLIPPY_TABLE):
        if table_lines(cargo, table[0]) != table:
            fault("Cargo.toml", f"{table[0]} differs from the standard")
    for rel in WORKSPACE_TOMLS:
        text = read(rel)
        if table_lines(text, "[lints]") != ["[lints]", "workspace = true"]:
            fault(rel, "[lints] workspace = true missing")
        if re.search(r"^\[lints\.", text, re.M):
            fault(rel, "has a [lints.*] table")
    if "#![forbid(unsafe_code)]" not in read("src/lib.rs"):
        fault("src/lib.rs", "#![forbid(unsafe_code)] missing")
    for rel, text in TEXTS.items():
        if norm(read(rel)) != norm(text):
            fault(rel, "differs from the standard text")
    try:
        opts = json.loads(read("tools/lint/tsconfig.lint.json") or "{}").get("compilerOptions")
    except json.JSONDecodeError:
        opts = None
    if opts != TSCONFIG:
        fault("tools/lint/tsconfig.lint.json", "compilerOptions differ from the standard")

    for path in files(root, (".rs",)):
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8")
        for m in re.finditer(r"#!?\[(?:cfg_attr\([^\]]*?,\s*)?allow\s*\(", text):
            fault(rel, f"allow( lint attribute at offset {m.start()}")
        for m in EXPECT_RE.finditer(text):
            if 'reason = "' not in m.group(1):
                fault(rel, f"expect attribute without reason at offset {m.start()}")
    for path in files(root, (".py",)):
        if "# no" + "qa" in path.read_text(encoding="utf-8"):
            fault(path.relative_to(root).as_posix(), "suppression comment of ruff found")

    base: Counter = Counter()
    total = 0
    for raw in read("tools/lint/baseline.txt").splitlines():
        if not raw.strip() or raw.startswith("#"):
            continue
        name, _, num = raw.rpartition(" ")
        base[name] = int(num)
        total += int(num)
    found = counts(root)
    for name in sorted(set(base) | set(found)):
        if base[name] != found[name]:
            fault(name, f"{found[name]} exceptions found, baseline has {base[name]}")

    faults += ruff_faults(root)
    return faults, total


def ruff_pairs(root: Path, config: str) -> set[tuple[str, str]] | None:
    """Return (file, code) pairs of ruff, or None when ruff is missing."""
    if shutil.which("ruff") is None:
        return None
    targets = [p.relative_to(root).as_posix() for d in ("tools", "tests")
               for p in files(root / d, (".py",)) if (root / d).is_dir()]
    if not targets:
        return set()
    cmd = ["ruff", "check", "--no-cache", "--config", config, "--output-format", "json", *targets]
    run = subprocess.run(cmd, cwd=root, capture_output=True, text=True, check=False)
    out = set()
    for item in json.loads(run.stdout or "[]"):
        out.add((Path(item["filename"]).resolve().relative_to(root.resolve()).as_posix(),
                 item["code"]))
    return out


def ruff_faults(root: Path) -> list[str]:
    """Compare ruff findings with ruff-baseline.toml."""
    rel = "tools/lint/ruff-baseline.toml"
    path = root / rel
    if not path.is_file():
        return [f"check_lints: {rel}: missing file"]
    lines = norm(path.read_text(encoding="utf-8"))
    if lines[:2] != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        return [f"check_lints: {rel}: must start with extend and the per-file table"]
    listed = set()
    for line in lines[2:]:
        m = re.match(r'"([^"]+)"\s*=\s*\[(.*)\]$', line)
        if not m:
            return [f"check_lints: {rel}: only extend and per-file ignores allowed: {line}"]
        listed |= {(m.group(1), c) for c in re.findall(r'"([^"]+)"', m.group(2))}
    found = ruff_pairs(root, "tools/lint/ruff.toml")
    if found is None:
        return []
    return [f"check_lints: {rel}: ruff finds {f} {c}, baseline differs"
            for f, c in sorted(found ^ listed)]


def self_test(root: Path) -> int:
    """Check a temporary copy, then break it three ways."""
    ignore = shutil.ignore_patterns("target", ".git", "node_modules")
    cases = [
        ("allow", "src/lib.rs", lambda t: t + "\n#[allow(dead_code)]\nfn x() {}\n"),
        ("pedantic", "Cargo.toml",
         lambda t: t.replace(f"pedantic = {G}", 'pedantic = "warn"')),
        ("expect", "src/lib.rs",
         lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn y() {}\n'),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        good = Path(tmp) / "good"
        shutil.copytree(root, good, ignore=ignore)
        faults, _ = check(good)
        if faults:
            print("check_lints: self-test: clean copy fails")
            return 1
        for name, rel, edit in cases:
            bad = Path(tmp) / name
            shutil.copytree(good, bad)
            target = bad / rel
            target.write_text(edit(target.read_text(encoding="utf-8")), encoding="utf-8")
            if not check(bad)[0]:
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
    for line in faults:
        print(line)
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
