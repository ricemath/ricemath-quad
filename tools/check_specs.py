"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation (and a `via:` line for each `read: via`), the routes O, X and P each with a
test file, and a fixture `file/key` with rows in tests/fixtures/<file>.tsv (key `all`: any
row). The status is `implemented` exactly when the signature of the spec is in the code of its
module (comments do not count; spaces, a trailing comma and `mut` before an argument name are
ignored); an implemented spec needs its test files. Each top-level `pub fn` of a function
module has a spec of the same name.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = ["gauss", "kronrod", "qag", "qags", "qagi", "extrapolation", "tanh_sinh", "exp_sinh",
           "sinh_sinh", "romberg", "adaptive_simpson", "sampled", "ooura", "filon", "cubature",
           "principal_value"]
KEYS = ["name", "module", "status", "row", "signature", "summary", "method", "quadpack", "fixture",
        "citations", "validation", "evaluations", "types"]
READ = {"direct", "via", "none"}


def canon(text: str) -> str:
    """Return text without spaces, `mut ` before a name and a trailing comma before `)`."""
    text = re.sub(r"(?<![&\w])mut\s+", "", text)
    text = re.sub(r"\s+", "", text)
    return text.replace(",)", ")")


def code_of(path: pathlib.Path) -> str:
    """Return the lines of path that are not `//` comment lines."""
    lines = path.read_text(encoding="utf-8").splitlines()
    return "\n".join(line for line in lines if not line.lstrip().startswith("//"))


def fixture_keys(name: str) -> set[str] | None:
    """Return the row keys of tests/fixtures/<name>.tsv, or None when the file is missing."""
    path = ROOT / "tests" / "fixtures" / f"{name}.tsv"
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8").splitlines()
    body = [line for line in text if not line.startswith("#")]
    return {line.split("\t", 1)[0] for line in body[1:]}


def load_modules(errors: list[str]) -> tuple[dict[str, str], dict[str, str]]:
    """Return the canonical code of each module and the module of each top-level pub fn."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    code, fns = {}, {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        code[mod] = canon(code_of(path))
        text = path.read_text(encoding="utf-8")
        for name in re.findall(r"^pub fn (\w+)", text, re.MULTILINE):
            fns[name] = mod
    return code, fns


def check_body(where: pathlib.Path, top: dict[str, str], text: str) -> tuple[list[str], list[str]]:
    """Return the faults of the signature, fixture, citations and routes, and the test files."""
    errors = []
    sig = top["signature"].strip().strip('"')
    if not sig.startswith("pub fn "):
        errors.append(f"{where}: signature must start with pub fn")
    file, _, key = top["fixture"].partition("/")
    keys = fixture_keys(file)
    if keys is None or (key != "all" and key not in keys):
        errors.append(
            f"{where}: fixture {top['fixture']} has no rows in tests/fixtures/{file}.tsv")
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    n_via_reads = len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE))
    if n_via_reads != len(re.findall(r"^\s+via:", text, re.MULTILINE)):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return errors, tests


def check_status(where: pathlib.Path, top: dict[str, str], code: dict[str, str],
                 tests: list[str]) -> tuple[list[str], bool]:
    """Return the faults of the status and whether the spec counts as implemented."""
    mod, status = top["module"], top["status"]
    sig = top["signature"].strip().strip('"')
    exists = canon(sig) in code.get(mod, "")
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"], False
    if exists != (status == "implemented"):
        fault = f"{where}: status {status}, but the signature in src/{mod}.rs exists: {exists}"
        return [fault], False
    if status == "implemented":
        return [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()], True
    return [], False


def check_spec(spec: pathlib.Path, code: dict[str, str]) -> tuple[list[str], str | None, bool]:
    """Return the faults of one spec, its name (None if keys are missing) and if implemented."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"], None, False
    name, mod = top["name"], top["module"]
    errors = []
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
        return errors, name, False
    body_errors, tests = check_body(where, top, text)
    status_errors, implemented = check_status(where, top, code, tests)
    return errors + body_errors + status_errors, name, implemented


def main() -> None:
    """Check each spec/*.yaml against the code and exit 1 on a fault."""
    errors: list[str] = []
    code, fns = load_modules(errors)
    seen, implemented = set(), 0
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        spec_errors, name, done = check_spec(spec, code)
        errors += spec_errors
        if name is not None:
            seen.add(name)
        implemented += int(done)
    errors += [f"src/{mod}.rs: pub fn {n} has no spec/{n}.yaml"
               for n, mod in fns.items() if n not in seen]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(seen)} specs, {implemented} implemented, all consistent")


if __name__ == "__main__":
    main()
