"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py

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
           "sinh_sinh", "romberg", "adaptive_simpson", "sampled"]
KEYS = ["name", "module", "status", "row", "signature", "summary", "method", "quadpack", "fixture",
        "citations", "validation", "evaluations", "types"]
READ = {"direct", "via", "none"}


def canon(text):
    text = re.sub(r"(?<![&\w])mut\s+", "", text)
    text = re.sub(r"\s+", "", text)
    return text.replace(",)", ")")


def code_of(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    return "\n".join(line for line in lines if not line.lstrip().startswith("//"))


def fixture_keys(name):
    path = ROOT / "tests" / "fixtures" / f"{name}.tsv"
    if not path.is_file():
        return None
    body = [line for line in path.read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    return {line.split("\t", 1)[0] for line in body[1:]}


def main():
    errors = []
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    code, fns = {}, {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        code[mod] = canon(code_of(path))
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.M):
            fns[name] = mod
    seen, implemented = set(), 0
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.M))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        name, mod, status = top["name"], top["module"], top["status"]
        seen.add(name)
        if spec.stem != name:
            errors.append(f"{where}: file name differs from name {name}")
        if mod not in MODULES:
            errors.append(f"{where}: module {mod} is not a function module")
            continue
        sig = top["signature"].strip().strip('"')
        if not sig.startswith("pub fn "):
            errors.append(f"{where}: signature must start with pub fn")
        file, _, key = top["fixture"].partition("/")
        keys = fixture_keys(file)
        if keys is None or (key != "all" and key not in keys):
            errors.append(f"{where}: fixture {top['fixture']} has no rows in tests/fixtures/{file}.tsv")
        reads = re.findall(r"^\s+read:\s*(\S+)", text, re.M)
        if not reads or any(r not in READ for r in reads):
            errors.append(f"{where}: each citation needs read: direct, via or none")
        if len(re.findall(r"^\s+read:\s*via\b", text, re.M)) != len(re.findall(r"^\s+via:", text, re.M)):
            errors.append(f"{where}: each citation with read: via needs a via: line")
        routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.M)
        tests = re.findall(r"^\s+test:\s*(\S+)", text, re.M)
        if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
            errors.append(f"{where}: needs the routes O, X and P, each with a test")
        exists = canon(sig) in code.get(mod, "")
        if status not in ("planned", "implemented"):
            errors.append(f"{where}: status must be planned or implemented")
        elif exists != (status == "implemented"):
            errors.append(f"{where}: status {status}, but the signature in src/{mod}.rs exists: {exists}")
        elif status == "implemented":
            implemented += 1
            errors += [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()]
    errors += [f"src/{mod}.rs: pub fn {n} has no spec/{n}.yaml" for n, mod in fns.items() if n not in seen]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(seen)} specs, {implemented} implemented, all consistent")


if __name__ == "__main__":
    main()
# noqa
