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
    "tools/lint/ruff.toml": "line-length = 100\n\n[lint]\nselect = [\"ALL\"]\nignore = ["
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
    out += [FAULT.format("src/lib.rs", "#![forbid(unsafe_code)] missing")
            for _ in range(1) if "#![forbid(unsafe_code)]" not in text["src/lib.rs"]]
    out += [FAULT.format(tsc, "compilerOptions differ") for _ in range(1) if opts != TSCONFIG]
    return out
