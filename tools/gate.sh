#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# Missing tools stop the run in its first seconds, all named at one time.
# shellcheck source=tools/gate_prereq.sh
. tools/gate_prereq.sh
gate_check_tools aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck dotnet eslint fpm g++ gcc gfortran gnat gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild kotlinc maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy php prettier prove pyright python3 qemu-aarch64 R Rscript ruff rustup staticcheck swift tsc x86_64-w64-mingw32-gcc || exit 1
python3 -c 'import setuptools, wheel' >/dev/null 2>&1 || { echo "MISSING TOOL: python modules setuptools and wheel" >&2; exit 1; }
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"
export RICEMATH_REPO_TESTS=1

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case "
$installed
" in
    *"
$1
"*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck g++ gcc gnat gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild maturin node perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
[ -f /usr/share/gpr/aunit.gpr ] || fail "required tool AUnit is not installed"
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown; do
  require_target "$target"
done
require_tool gfortran
PATH="$HOME/.local/rlang/bin:$PATH" require_tool fpm
cobc_major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || fail "required tool cobc must be GnuCOBOL 3 or later"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])') || fail "required Python header Python.h is missing"
[ -f "$PY_INC/Python.h" ] || fail "required Python header Python.h is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

for tool in eslint prettier; do
  require_tool "$tool"
done
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is missing"
done

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
python3 - <<'PYTHON'
from pathlib import Path
import re
import sys
for path in sorted(Path(".github/workflows").glob("*.yml")):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.match(r"^\s*(?:-\s*)?uses:", line) and not re.fullmatch(
            r"\s*(?:-\s*)?uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-fA-F]{40} # \S.*", line
        ):
            print(f"{path}:{number}: workflow action must use a full commit hash and tag comment", file=sys.stderr)
            sys.exit(1)
PYTHON

step "workflow action pins: known-bad pypi pin and short shas"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm publish workflow: publish only on tag npm-v*, environment npm"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflow runners: no retired macOS runner"
python3 -I - <<'PYTHON'
from pathlib import Path
import re
import sys

# Retired GitHub runners: a job on them never starts, so no workflow may name them.
RETIRED = re.compile(r"\bmacos-1[34]\b")
for path in sorted(Path(".github/workflows").glob("*.yml")):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if RETIRED.search(line):
            print(f"{path}:{number}: retired runner macos-13 or macos-14 must not be used", file=sys.stderr)
            sys.exit(1)
PYTHON

step "pyrmathquad wheels workflow: PyPI publish job"
python3 -I - <<'PYTHON'
from pathlib import Path
import re
import sys

# Plain text parse of .github/workflows/wheels.yml (no YAML dependency).
def fail(message):
    sys.exit(f"wheels workflow: {message}")


text = Path(".github/workflows/wheels.yml").read_text()
lines = text.splitlines()
on_start = lines.index("on:")
jobs_start = lines.index("jobs:")
trigger = "\n".join(lines[on_start:jobs_start])
tags = re.findall(r'tags:\s*\[(.*?)\]', trigger)
if tags != ['"py-v*"']:
    fail('push tags must be exactly ["py-v*"]')
if "workflow_dispatch:" not in trigger:
    fail("workflow_dispatch trigger is required")

# Split the jobs into blocks: a job key is two spaces and a name at the start of a line.
blocks = {}
current = None
for line in lines[jobs_start + 1:]:
    match = re.fullmatch(r"  ([A-Za-z][\w-]*):", line)
    if match:
        current = match.group(1)
        blocks[current] = []
    elif current is not None:
        blocks[current].append(line)
if "publish" not in blocks:
    fail("job publish is missing")
if "wheels" not in blocks:
    fail("build job wheels is missing")
publish = "\n".join(blocks["publish"])
if not re.search(r"^    needs: wheels$", publish, re.M):
    fail("job publish must need the build job wheels")
if "name: pypi" not in publish or "url: https://pypi.org/p/pyrmathquad" not in publish:
    fail("publish environment must be pypi with url https://pypi.org/p/pyrmathquad")
if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
    fail("publish must run only on a refs/tags/py-v tag")
for name, body in blocks.items():
    has_id_token = any("id-token: write" in line for line in body)
    if has_id_token and name != "publish":
        fail(f"id-token: write is allowed only in publish, found in {name}")
if "id-token: write" not in publish:
    fail("publish must have id-token: write")
if "python/pyproject.toml" not in publish or "refs/tags/py-v" not in publish:
    fail("publish must check the version against the py-v tag")
if "packages-dir: dist" not in publish or "pypa/gh-action-pypi-publish@" not in publish:
    fail("publish must use pypa/gh-action-pypi-publish with packages-dir dist")
for number, line in enumerate(lines, 1):
    if re.match(r"^\s*(?:-\s*)?uses:", line) and not re.fullmatch(
        r"\s*(?:-\s*)?uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-fA-F]{40} # \S.*", line
    ):
        fail(f"line {number}: uses must be pinned to 40 hex characters with a version comment")
PYTHON

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYTHON'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f"release files: {message}")


# Read the seed's scalar CFF fields without a third-party YAML dependency.
def scalar(value):
    value = value.strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


try:
    citation = Path("CITATION.cff").read_text()
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(r"([\w-]+):\s*(.*)", line)
        if match:
            key, value = match.groups()
            require(key not in fields, f"duplicate CFF field {key}")
            fields[key] = scalar(value)
        owner = re.fullmatch(r"\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*)", line)
        if owner:
            require(owner[2].strip() in ('""', "''"), f"CFF {owner[1]} must be empty")
    require(fields.get("cff-version") == "1.2.0", "CFF cff-version must be 1.2.0")
    require(isinstance(fields.get("title"), str) and bool(fields["title"]), "CFF title is required")
    require(fields.get("license") == "MIT OR Apache-2.0", "CFF license must be MIT OR Apache-2.0")
    zenodo = json.loads(Path(".zenodo.json").read_text())
    require(isinstance(zenodo, dict), "Zenodo metadata must be an object")
    require(zenodo.get("title") == fields["title"], "release titles must match")
    require(zenodo.get("license") == "MIT OR Apache-2.0", "Zenodo license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        require(zenodo.get(key) == "", f"Zenodo {key} must be empty")
    creators = zenodo.get("creators")
    require(isinstance(creators, list) and bool(creators), "Zenodo creators are required")
    for creator in creators:
        require(isinstance(creator, dict) and creator.get("orcid") == "", "creator orcid must be empty")
except (OSError, ValueError) as error:
    sys.exit(f"release files: {error}")
PYTHON

step "pyrmathquad version equals the crate version"
python3 -I - <<'PYTHON'
from pathlib import Path
import sys
import tomllib

crate = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
python = tomllib.loads(Path("python/pyproject.toml").read_text())["project"]["version"]
if python != crate:
    sys.exit(f"python version: python/pyproject.toml has {python}, Cargo.toml has {crate}")
PYTHON

step "crates.io package: file list and size"
python3 -I - <<'PYTHON'
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

# Paths outside the fixed set that Cargo.toml names as a bench or test target; a missing target path
# makes the manifest invalid, in the package and in the source package of the Python module.
EXTRA = ("benches/batch.rs", "tools/lint/test_properties.rs", "tools/lint/test_edge_inputs.rs")
FIXED = (
    "Cargo.toml",
    "Cargo.toml.orig",
    "Cargo.lock",
    ".cargo_vcs_info.json",
    "README.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "NOTICE",
    "PROVENANCE.md",
    "CHANGELOG.md",
    "CITATION.cff",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit(f"crates.io package: {message}")


def allowed(path):
    if path in FIXED or path.startswith(("src/", "tests/", "examples/")):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


command = ["cargo", "package", "--list", "--allow-dirty", "--offline"]
try:
    result = subprocess.run(command, capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"{' '.join(command)} cannot run: {error}")
if result.returncode != 0:
    fail(f"{' '.join(command)} failed with exit {result.returncode}: {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path {path} is not allowed in the package (add it to include and EXTRA only if a test reads it)")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path {path} is not in the package")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT} bytes")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYTHON

step "crates.io package: unpacked package passes its own tests with no python3, node or git"
cargo package --no-verify --allow-dirty --offline >/dev/null
python3 -I - <<'PYTHON'
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

root = Path.cwd()
crates = sorted((root / "target" / "package").glob("ricemath-quad-*.crate"))
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")
# The folder name depends only on this checkout: the test binaries in target/package-test hold the
# path of the unpacked crate, so a new random name for each run would leave stale binaries.
work = Path(tempfile.gettempdir()) / ("quad-package-test-" + hashlib.sha1(str(root).encode()).hexdigest()[:10])
shutil.rmtree(work, ignore_errors=True)
work.mkdir(parents=True)
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    # The tar file keeps old times; cargo keeps the old test binaries (with the old folder path) when
    # the source times are old. Set every time to now so that cargo builds the tests again.
    for path in work.rglob("*"):
        os.utime(path, None)
    unpacked = [p for p in work.iterdir() if p.is_dir() and p.name.startswith("ricemath-quad-")]
    if len(unpacked) != 1:
        sys.exit("package test: the crate file has not exactly one folder")
    bindir = work / "bin"
    bindir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            (bindir / tool).symlink_to(found)
    for tool in ("python3", "node", "git"):
        script = bindir / tool
        script.write_text(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bindir)
    env["CARGO_TARGET_DIR"] = str(root / "target" / "package-test")
    env.pop("RICEMATH_REPO_TESTS", None)
    env.setdefault("HOME", str(Path.home()))
    result = subprocess.run(["cargo", "test", "--offline", "--no-fail-fast"], cwd=unpacked[0], env=env,
                            capture_output=True, text=True, check=False)
    if result.returncode != 0:
        sys.stdout.write("\n".join(l for l in result.stdout.splitlines() if "FAILED" in l or "panicked" in l or "test result" in l)[-20000:])
        sys.stderr.write(result.stderr[-20000:])
        sys.exit(f"package test: cargo test failed with exit {result.returncode}")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYTHON

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function has a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "NOTICE carries the licence texts of the compiled crates (standard-library check)"
python3 -I tools/third_party_notices.py --check

step "sources and methods of every public function (standard-library check)"
python3 -I tools/bibliography.py --check
python3 -I -m unittest discover -s tests/bibliography -p "test_*.py"

step "user pages: plain words, footer and banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "every public function keeps its Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "no C files in capi: nothing to lint"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC;
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES;
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-quad --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-quad --features simd
cargo build --offline --locked $J -p ricemath-quad --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_QUAD_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-quad --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-quad --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-quad --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=qemu-aarch64
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-quad --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels --test plain_api

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-quad-capi
mkdir -p target/capi

step "C library: header equals exports"
python3 -I tools/test_check_c_exports.py
python3 -I tools/check_c_exports.py target/release/libricemath_quad_capi.a capi/include/ricemath_quad.h

step "C library: header is valid C99 and C++11, and each declared function links"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/link.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/capi/link
target/capi/link
printf '#include "ricemath_quad.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_quad_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: every example block of docs/c-api.md runs and prints what the page shows"
node capi/tests/readme.mjs

step "Java: required tools, Java 22 API, strict compiler and javadoc"
for tool in javac java javadoc jar; do
  require_tool "$tool"
done
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/quad/*.java java/src/test/java/com/ricemath/quad/*.java
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/doc java/src/main/java/com/ricemath/quad/*.java

step "Java: header coverage, fixture replay, errors, callbacks, threads, loader and user page"
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/java/catalog_results.tsv
rm -rf target/java/packed
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) java_platform=linux-x86_64 ;;
  Linux-aarch64 | Linux-arm64) java_platform=linux-aarch64 ;;
  *) fail "no Java jar platform folder for $(uname -s)-$(uname -m)" ;;
esac
mkdir -p "target/java/packed/native/$java_platform"
cp target/release/libricemath_quad_capi.so "target/java/packed/native/$java_platform/"
jar --create --file target/java/packed-test.jar -C target/java/packed . -C target/java com/ricemath/quad
JAVA_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so"
for test in CoverageTest SampledTest ReplayTest BehaviorTest PageTest LoaderTest; do
  java_test_input=target/java/catalog_results.tsv
  [ "$test" != LoaderTest ] || java_test_input=target/java/packed-test.jar
  java --enable-native-access=ALL-UNNAMED -Dricemath.quad.lib="$JAVA_QUAD_LIB" -cp target/java "com.ricemath.quad.$test" "${java_test_input}"
done

step "C#: required tools, restore with no package source, strict build, format check"
require_tool dotnet
mkdir -p target/csharp
dotnet restore csharp/tests/RiceMath.Quad.Tests.csproj --configfile csharp/nuget.config
dotnet build csharp/tests/RiceMath.Quad.Tests.csproj -c Release --no-restore -warnaserror
dotnet format csharp/tests/RiceMath.Quad.Tests.csproj --verify-no-changes --no-restore

step "C#: header coverage, fixture replay, errors, callbacks, threads, loader and user page"
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/csharp/catalog_results.tsv
dotnet target/csharp/bin/RiceMath.Quad.Tests/Release/net10.0/RiceMath.Quad.Tests.dll target/csharp/catalog_results.tsv "$PWD"

step "C#: NuGet package for this platform, version check, replay from the package only"
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) nuget_rid=linux-x64; nuget_file=libricemath_quad_capi.so ;;
  Linux-aarch64 | Linux-arm64) nuget_rid=linux-arm64; nuget_file=libricemath_quad_capi.so ;;
  Darwin-x86_64) nuget_rid=osx-x64; nuget_file=libricemath_quad_capi.dylib ;;
  Darwin-arm64) nuget_rid=osx-arm64; nuget_file=libricemath_quad_capi.dylib ;;
  *) fail "no NuGet runtime folder for $(uname -s)-$(uname -m)" ;;
esac
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp/native target/csharp/pkg target/csharp/packages
mkdir -p "target/csharp/native/runtimes/$nuget_rid/native" target/csharp/pkg
cp "target/release/$nuget_file" "target/csharp/native/runtimes/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.Quad.csproj -c Release -o target/csharp/pkg -p:Version="$cargo_version" -p:NativeRuntimes="$PWD/target/csharp/native"
python3 -I - "$cargo_version" "$nuget_rid" <<'PYTHON'
import re
import sys
import zipfile

version, rid = sys.argv[1:3]
with zipfile.ZipFile(f"target/csharp/pkg/RiceMath.Quad.{version}.nupkg") as pkg:
    names = pkg.namelist()
    nuspec = pkg.read("RiceMath.Quad.nuspec").decode()
def tag(name):
    found = re.search(rf"<{name}(?: [^>]*)?>([^<]*)</{name}>", nuspec)
    return found.group(1) if found else None
assert tag("id") == "RiceMath.Quad", tag("id")
assert tag("version") == version, (tag("version"), version)
assert tag("license") == "MIT OR Apache-2.0", tag("license")
assert tag("readme") == "README.md" and "README.md" in names
assert re.search(r'<repository [^>]*url="https://github\.com/[^"]+"', nuspec), "repository url"
assert tag("projectUrl").rstrip("/") == "https://ricemath.com", tag("projectUrl")
assert "<dependency " not in nuspec, "package dependency"
assert any(n.startswith(f"runtimes/{rid}/native/") for n in names), names
assert any(n.endswith("RiceMath.Quad.xml") for n in names), "XML documentation"
PYTHON
dotnet restore csharp/package-test/RiceMath.Quad.PackageTests.csproj --configfile csharp/package-test/nuget.config --packages target/csharp/packages -p:PackageVersion="$cargo_version"
dotnet build csharp/package-test/RiceMath.Quad.PackageTests.csproj -c Release --no-restore -warnaserror -p:PackageVersion="$cargo_version"
env -u RICEMATH_QUAD_LIB dotnet target/csharp/bin/RiceMath.Quad.PackageTests/Release/net10.0/RiceMath.Quad.PackageTests.dll target/csharp/catalog_results.tsv "$PWD"
bash csharp/pack.sh

step "Java: replay from the packed jar with no library property and no library path; pom.xml"
env -u RICEMATH_QUAD_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/packed-test.jar com.ricemath.quad.ReplayTest target/java/catalog_results.tsv
env -u RICEMATH_QUAD_LIB java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/packed-test.jar com.ricemath.quad.LoaderTest target/java/packed-test.jar
python3 -I - <<'PYTHON'
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

def fail(message):
    sys.exit(f"maven: {message}")

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()  # a parse error here means pom.xml is not well formed
def text(path):
    node = root.find(path, ns)
    return (node.text or "").strip() if node is not None else ""
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    if not text(path):
        fail(f"pom.xml field {path} is missing")
if (text("m:groupId"), text("m:artifactId"), text("m:url")) != ("com.ricemath", "ricemath-quad", "https://ricemath.com"):
    fail("pom.xml groupId, artifactId or url is wrong")
names = [(n.text or "") for n in root.findall("m:licenses/m:license/m:name", ns)]
if not (any("MIT" in n for n in names) and any("Apache" in n for n in names)):
    fail("pom.xml must list the MIT and Apache-2.0 licences")
if root.find("m:dependencies", ns) is not None:
    fail("pom.xml must have no dependency")
artifacts = {n.text for n in root.iter("{http://maven.apache.org/POM/4.0.0}artifactId")}
for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
    if plugin not in artifacts:
        fail(f"pom.xml lacks {plugin}")
cargo = re.search(r'^version = "([^"]+)"', Path("Cargo.toml").read_text(), re.M).group(1)
if text("m:version") != cargo:
    fail(f"pom.xml version {text('m:version')} is not the Cargo.toml version {cargo}")

lines = Path(".github/workflows/maven.yml").read_text().splitlines()
tags = [l for l in lines if re.match(r"\s*tags:", l)]
if tags != ["    tags: ['v*']"]:
    fail("the only push trigger must be tags: ['v*']")
for number, line in enumerate(lines, 1):
    if re.match(r"\s*(?:-\s*)?uses:", line):
        if not re.fullmatch(r"\s*(?:-\s*)?uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40} # \S.*", line):
            fail(f"line {number}: action must have a full commit id")
        if "uses: ricemath/" in line:
            fail(f"line {number}: no uses: line may name a ricemath workflow")
text_all = "\n".join(lines)
publish = text_all[text_all.index("\n  publish:"):]
if "environment: maven-central" not in publish or "startsWith(github.ref_name, 'v')" not in publish:
    fail("publish must run only on a v tag, from the environment maven-central")
if "mvn" in text_all[:text_all.index("\n  publish:")] and "deploy" in text_all[:text_all.index("\n  publish:")]:
    fail("only the publish job may deploy")
print("maven pom and workflow OK")
PYTHON

step "Kotlin: required tool, strict compile over the Java classes, coverage, replay, errors and user page"
command -v kotlinc >/dev/null 2>&1 || { echo "ERROR: required tool kotlinc is not installed"; exit 1; }
kotlin_home=$(dirname "$(readlink -f "$(command -v kotlinc)")")/..
kotlin_stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$kotlin_stdlib" ] || fail "required file kotlin-stdlib.jar is missing next to kotlinc"
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/quad/*.java
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:$kotlin_stdlib" -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/quad/kotlin/*.kt kotlin/src/test/kotlin/*.kt
for test in coverage replay errors page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.quad.lib="$PWD/target/release/libricemath_quad_capi.so" -cp "target/kotlin/classes:target/kotlin/java:$kotlin_stdlib" TestMainKt "$test"
done

step "PHP: required tool, version and FFI, declarations, syntax, coverage, replay, errors, loader and user page"
command -v php >/dev/null 2>&1 || { echo "ERROR: required tool php is not installed"; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP 8.2 or later is required"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"
python3 -I tools/gen_php.py --check
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
mkdir -p target/php
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/php/catalog_results.tsv
for php_file in $(find php -name '*.php' | sort); do
  php -l "$php_file" >/dev/null || fail "php -l failed for $php_file"
done
for test in coverage replay errors loader page; do
  RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" php -d ffi.enable=1 "php/tests/$test.php" target/php/catalog_results.tsv
done

step "Swift: required tool, generated file, tests (coverage, replay, errors, four threads, page) and user page example"
command -v swift >/dev/null 2>&1 || { echo "ERROR: required tool swift is not installed"; exit 1; }
python3 -I tools/gen_swift.py --check
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
mkdir -p target/swift
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/swift/catalog_results.tsv
swift_link=(-Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
swift test --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors "${swift_link[@]}" 2>&1 | tee target/swift/test.log
! grep -qi 'skipped' target/swift/test.log || fail "a Swift test was skipped"
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' target/swift/test.log || fail "no Swift test was executed, or a test failed"
grep -Eq 'Swift replay: [1-9][0-9]* compared results' target/swift/test.log || fail "the Swift replay compared no result"
swift build --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors "${swift_link[@]}"
target/swift/debug/RiceMathQuadExample > target/swift/example.actual
awk '$0 == "```swift" && !done { block = 1; next } block && $0 == "```" { block = 0; done = 1 } block { print }' swift/README.md > target/swift/page_program.swift
awk '$0 == "Output:" { marker = 1; next } marker && $0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' swift/README.md > target/swift/page_output.txt
test -s target/swift/page_program.swift
test -s target/swift/page_output.txt
diff -u target/swift/page_program.swift swift/Sources/RiceMathQuadExample/main.swift
diff -u target/swift/page_output.txt target/swift/example.actual

step "Visual Basic: required tool, restore with no package source, strict build, tests and user page example"
command -v dotnet >/dev/null 2>&1 || { echo "ERROR: required tool dotnet is not installed"; exit 1; }
mkdir -p target/vb/nosrc
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/vb/catalog_results.tsv
for vb_project in vb/tests/RiceMath.Quad.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$vb_project" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$vb_project" -c Release --no-restore -warnaserror
done
RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" dotnet target/vb/bin/RiceMath.Quad.Vb.Tests/Release/net10.0/RiceMath.Quad.Vb.Tests.dll target/vb/catalog_results.tsv "$PWD" | tee target/vb/test.log
grep -Eq 'Visual Basic replay: [1-9][0-9]* compared results' target/vb/test.log || fail "the Visual Basic replay compared no result"
RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.actual
awk '$0 == "```vb" && !done { block = 1; next } block && $0 == "```" { block = 0; done = 1 } block { print }' vb/README.md > target/vb/page_program.vb
awk '$0 == "Output:" { marker = 1; next } marker && $0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' vb/README.md > target/vb/page_output.txt
test -s target/vb/page_program.vb
test -s target/vb/page_output.txt
diff -u target/vb/page_program.vb vb/example/Program.vb
diff -u target/vb/page_output.txt target/vb/example.actual

step "WebAssembly: module builds; wrapper smoke test and types check under Node"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-quad-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm target/wasm/ricemath_quad_wasm.wasm
node tools/wasm-replay/check-types.mjs target/wasm/ricemath_quad_wasm.wasm
node tools/wasm-replay/smoke.mjs target/wasm/ricemath_quad_wasm.wasm
node tools/wasm-replay/forced.mjs target/wasm/ricemath_quad_wasm.wasm
node wasm/tests/oscillating.mjs target/wasm/ricemath_quad_wasm.wasm
node wasm/tests/coverage.mjs
node wasm/tests/sampled.mjs target/wasm/ricemath_quad_wasm.wasm
node wasm/tests/principal_value.mjs target/wasm/ricemath_quad_wasm.wasm

step "WebAssembly: fixture replay under Node, same bits as the Rust core (f64 and f32)"
cargo clippy --offline --locked $J -p ricemath-quad-wasm --features catalog --all-targets -- -D warnings
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-quad-wasm --features catalog
cp target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm target/wasm/ricemath_quad_wasm_catalog.wasm
cargo run --offline --locked $J --quiet --release -p ricemath-quad-wasm --features catalog --example catalog_results > target/wasm/catalog_results.tsv
node tools/wasm-replay/replay.mjs target/wasm/ricemath_quad_wasm_catalog.wasm < target/wasm/catalog_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_quad_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: npm page README example runs on the built package"
node --test wasm/tests/readme.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || { echo "$f differs from tests/fixtures/${f##*/}"; exit 1; }
done
(cd go && go build ./...)
(cd go && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
git archive --format=tar HEAD go > "$go_tmp/source.tar"
tar -xf "$go_tmp/source.tar" -C "$go_tmp"
(
  cd "$go_tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/quad
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_tmp"

step "Ada: build with warnings as errors (ada/)"
ada_obj="$PWD/target/ada"
export RICEMATH_ADA_OBJ="$ada_obj" GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
(cd ada && gprbuild -p -q -P ricemath_quad.gpr)
step "Ada: coverage of the C header"
python3 -I tools/check_ada_coverage.py
step "Ada: gnatformat --check"
(cd ada && gnatformat --check -P ricemath_quad.gpr && gnatformat --check -P tests.gpr)
step "Ada: gnatcheck"
gnatcheck_report="$ada_obj/lib/gnatcheck.out"
rm -f "$gnatcheck_report"
if ! gnatcheck_run=$(cd ada && gnatcheck -q -P ricemath_quad.gpr -rules -from=gnatcheck.rules 2>&1); then
  gnatcheck_findings=$(grep -E '[^ ]+\.ad[bs]:[0-9]+:[0-9]+' "$gnatcheck_report" 2>/dev/null || true)
  if [ -n "$gnatcheck_findings" ]; then
    printf '%s\n' "$gnatcheck_findings"
  else
    printf 'gnatcheck output:\n%s\n' "$gnatcheck_run"
    printf 'no finding with file, line and column in: %s\n' "$gnatcheck_report"
  fi
  fail "gnatcheck reports findings"
fi
step "Ada: gnatprove level 2, silver, SPARK units"
(cd ada && gnatprove -P ricemath_quad.gpr --level=2 --mode=silver --quiet --warnings=error)
step "Ada: AUnit tests for Float and Long_Float"
(cd ada && gprbuild -p -q -P tests.gpr)
"$ada_obj/bin/test_runner"
test -z "$(git ls-files --others --exclude-standard ada)" || fail "the Ada build left a file under ada/"
test -z "$(git ls-files ada/obj build-tmp docs/gate-logs)" || fail "git tracks generated build or scratch output"

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python; ruff format --config tools/lint/ruff.toml --check python
step "Python: every public name of pyrmathquad has a complete type (pyright --verifytypes)"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is missing: install it to check python/ types (not skipped)"
PYTHONPATH=python pyright --verifytypes pyrmathquad --ignoreexternal || fail "pyright --verifytypes pyrmathquad: completeness is below 100 percent"
step "Python: package tests under pytest (ctypes over the C library)"
cargo clippy --offline --locked $J -p ricemath-quad-capi --features catalog --all-targets -- -D warnings
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog --target-dir target/python
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/python/catalog_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/python/release/libricemath_quad_capi.so" RICEMATH_QUAD_CATALOG="$PWD/target/python/catalog_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: wheel build, install and replay"
if python3 -c 'import setuptools, wheel' >/dev/null 2>&1; then
  python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/wheels", "target/wheel-venv", "target/wheel-run", "python/build", "python/pyrmathquad/__pycache__")]'
  # python/pyproject.toml builds with maturin: the pyo3 module pyrmathquad._native_pyo3 and the ctypes layer.
  bash tools/python/stage_licences.sh
  (cd python && CARGO_TARGET_DIR="$PWD/../target/wheel-build" CARGO_BUILD_JOBS=2 maturin build --offline --locked --release -i python3 -o ../target/wheels)
  WHEELS=$(find target/wheels -name '*.whl')
  test "$(printf '%s\n' "$WHEELS" | wc -l)" -eq 1 || fail "expected exactly one wheel: $WHEELS"
  case "$WHEELS" in
    target/wheels/pyrmathquad-0.1.2-cp311-abi3-*.whl) ;;
    *) fail "unexpected wheel name: $WHEELS" ;;
  esac
  python3 -I tools/python/check_wheel_licences.py target/wheels
  python3 -I -m zipfile -l "$WHEELS" | grep -q 'pyrmathquad/_native_pyo3' || fail "wheel has no pyrmathquad/_native_pyo3 module"
  python3 -I -m zipfile -l "$WHEELS" | grep -q 'pyrmathquad/_native.py' || fail "wheel has no ctypes layer"
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEELS"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_QUAD_LIB PYTHONPATH
    ../wheel-venv/bin/python -I -c 'import pyrmathquad, pyrmathquad._native_pyo3 as n; assert "wheel-venv" in n.__file__, n.__file__; assert pyrmathquad._backend is n; assert pyrmathquad.qag is n.qag'
    # The replay through the pyo3 module and the parity test load the C library only for reference callbacks.
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$OLDPWD/target/python/release/libricemath_quad_capi.so" RICEMATH_QUAD_CATALOG="$OLDPWD/target/python/catalog_results.tsv" \
      ../wheel-venv/bin/python -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/pyo3/tests/test_replay.py" "$OLDPWD/python/pyo3/tests/test_parity.py"
  )
else
  echo "MISSING TOOL: python modules setuptools and wheel"; exit 1
fi

step "Python: example of docs/python.md, output as in the document"
mkdir -p target/python
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" python3 python/examples/example.py > target/python/example.actual
awk '
  $0 == "<!-- expected output of python/examples/example.py -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/python.md > target/python/example.expected
test -s target/python/example.expected
diff -u target/python/example.expected target/python/example.actual

step "Python: worked examples page output matches its examples"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" \
  python3 -I tools/document_examples.py

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
(
  export CARGO_TARGET_DIR="$PWD/target/pyo3" CARGO_BUILD_JOBS=2
  cargo fmt --manifest-path python/pyo3/Cargo.toml --check
  cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
  cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
  python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/pyo3/wheels", "target/pyo3/site")]'
  maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
  python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
  PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_QUAD_LIB="$PWD/target/python/release/libricemath_quad_capi.so" RICEMATH_QUAD_CATALOG="$PWD/target/python/catalog_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
)

step "Python: source package (sdist) holds the Rust sources and no built library; install with no C library"
python3 -I tools/gen_keep.py --check
python3 -I tools/test_gen_keep.py
python3 -c 'import shutil; shutil.rmtree("target/sdist", ignore_errors=True)'
python3 -I tools/test_build_sdist.py
python3 -I tools/test_wheel_licences.py
CARGO_TARGET_DIR="$PWD/target/sdist-build" bash tools/python/build_sdist.sh target/sdist
python3 -I - <<'PYTHON'
import glob
import sys
import tarfile

archives = glob.glob("target/sdist/*.tar.gz")
if len(archives) != 1:
    sys.exit(f"sdist: expected exactly one source package, found {archives}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
for needed in ("src/lib.rs", "capi/src/lib.rs", "capi/Cargo.toml", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if needed not in names:
        sys.exit(f"sdist: {needed} is missing")
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
bad = [name for name in names if name.endswith(banned) or ".so." in name]
if bad:
    sys.exit(f"sdist: built library files in the source package: {bad}")
if any("/_lib/" in "/" + name for name in names):
    sys.exit("sdist: a _lib/ folder is in the source package")
print(f"sdist: {archives[0]} holds {len(names)} files, no built library")
PYTHON
bash tools/python/sdist_install_check.sh target/sdist target/python/catalog_results.tsv
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo check --offline --locked --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  podchecker -warnings -warnings "$f"
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $PERL_FILES
if grep -rnE '##[[:space:]]*no critic' perl | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z]+::[A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: a '## no critic' line lacks a named policy and ' -- ' reason" >&2
  exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results -- --perl-replay > target/perl/fixture_results.tsv
RICEMATH_QUAD_LIB="$PWD/target/release/libricemath_quad_capi.so" RICEMATH_QUAD_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r -v perl/t > target/perl/prove.out 2>&1 || { cat target/perl/prove.out; fail "Perl tests failed"; }
cat target/perl/prove.out
if grep -qi '# skip' target/perl/prove.out; then fail "Perl tests skipped in the gate: the library and results must be present"; fi

step "Perl: standalone tarball test outside the repository"
PERL_SRC_TMP=$(mktemp -d)
PERL_UNPACK_TMP=$(mktemp -d)
cp -R perl/. "$PERL_SRC_TMP/"
(cd "$PERL_SRC_TMP" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_SRC_TMP/Math-RiceMath-Quad-v0.1.2.tar.gz" -C "$PERL_UNPACK_TMP"
(cd "$PERL_UNPACK_TMP/Math-RiceMath-Quad-v0.1.2" && perl Makefile.PL && RICEMATH_QUAD_LIB="$OLDPWD/target/release/libricemath_quad_capi.so" make test)


step "COBOL: lint of the test data tool"
ruff check --config tools/lint/ruff.toml cobol/tests/make_cases.py cobol/tests/check_coverage.py
step "COBOL: build and replay of the fixture cases over the static C library (cobol/)"
mkdir -p target/cobol
python3 -I cobol/tests/make_cases.py tests/fixtures target/cobol/cases.dat
cobc -x -free -Wall -fstatic-call -I cobol/copy -I cobol/tests -o target/cobol/rmq-replay cobol/tests/rmq-replay.cob target/release/libricemath_quad_capi.a -ldl -lpthread -lm
RMQ_CASES="$PWD/target/cobol/cases.dat" target/cobol/rmq-replay | tee target/cobol/replay.out
tail -n 1 target/cobol/replay.out | grep -qx 'COBOL OK' || fail "COBOL replay failed"
cobc -x -free -Wall -fstatic-call -I cobol/copy -o target/cobol/rmq-sampled cobol/tests/rmq-sampled.cob target/release/libricemath_quad_capi.a -ldl -lpthread -lm
target/cobol/rmq-sampled | tee target/cobol/sampled.out
tail -n 1 target/cobol/sampled.out | grep -qx 'COBOL SAMPLED OK' || fail "COBOL sampled-data test failed"
python3 -I cobol/tests/check_coverage.py || fail "COBOL page misses a function of the C header"
python3 -I cobol/tests/check_coverage.py --self-test || fail "COBOL coverage test does not name a missing function"
step "COBOL: example of cobol/README.md, output as in the page"
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/example cobol/examples/example.cob target/release/libricemath_quad_capi.a -ldl -lpthread -lm
target/cobol/example > target/cobol/example.actual
awk '
  $0 == "<!-- expected output of cobol/examples/example.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/example.expected
test -s target/cobol/example.expected
diff -u target/cobol/example.expected target/cobol/example.actual

step "Fortran: build and run all tests of fortran/ over the shared C library"
cargo build --offline --locked $J --release -p ricemath-quad-capi --features catalog
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results -- --perl-replay > target/fortran/fixture_results.tsv
test -s target/fortran/fixture_results.tsv || fail "Fortran: the fixture results file is empty"
bash fortran/run_tests.sh target/release target/fortran/fixture_results.tsv > target/fortran/tests.out 2>&1 || { cat target/fortran/tests.out; fail "Fortran tests failed"; }
cat target/fortran/tests.out
if grep -q 'SKIP' target/fortran/tests.out; then fail "Fortran tests skipped in the gate: the results file must be present"; fi
step "Fortran: example of fortran/README.md, output as in the page"
(cd fortran && PATH="$HOME/.local/rlang/bin:$PATH" LD_LIBRARY_PATH="$PWD/../target/release" fpm run --example example --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release") > target/fortran/example.out 2>&1 || { cat target/fortran/example.out; fail "Fortran example failed"; }
grep -E '^(qags|trapezoid|empty list|reason):' target/fortran/example.out > target/fortran/example.actual
awk '
  $0 == "<!-- expected output of fortran/examples/example.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/fortran/example.expected
test -s target/fortran/example.expected
diff -u target/fortran/example.expected target/fortran/example.actual

step "R:install the package from a copy and run testthat (r/)"
R_SRC_TMP=$(mktemp -d)
R_LIB_TMP=$(mktemp -d)
cp -R r/. "$R_SRC_TMP/"
RICEMATH_QUAD_INCLUDE="$PWD/capi/include" RICEMATH_QUAD_LIBDIR="$PWD/target/release" R CMD INSTALL --library="$R_LIB_TMP" "$R_SRC_TMP"
R_LIBS="$R_LIB_TMP" Rscript -e 'library(testthat); library(ricemathquad); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)' > target/r-testthat.out 2>&1 || { cat target/r-testthat.out; fail "R tests failed"; }
cat target/r-testthat.out

step "Excel: functions.json matches the JSDoc"
node excel/tools/addin.mjs functions-json --check

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --erasableSyntaxOnly --allowImportingTsExtensions --module nodenext \
  --moduleResolution nodenext --target es2022 --skipLibCheck --verbatimModuleSyntax \
  --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" \
  excel/tests/*.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line[[:space:]]+[@A-Za-z0-9/_-]+[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "FAIL: an 'eslint-disable' line lacks a named rule and ' -- ' reason" >&2
  exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
node excel/tools/addin.mjs check-manifest

step "Excel: custom functions under Node over the wasm module"
if [ ! -f target/wasm/ricemath_quad_wasm.wasm ] || [ ! -f target/wasm/catalog_results.tsv ]; then
  fail "the wasm target is not built; Excel custom function tests cannot run"
else
  RICEMATH_QUAD_WASM="$PWD/target/wasm/ricemath_quad_wasm.wasm" RICEMATH_QUAD_RESULTS="$PWD/target/wasm/catalog_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
node excel/tools/addin.mjs build target/excel/dist

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_require() { require_tool "$XLL_CC"; require_target "$XLL_TARGET"; }
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
XLL_SECONDS=$SECONDS
xll_require
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-quad-capi
printf "XLL static library: %s seconds\n" "$((SECONDS - XLL_SECONDS))"
step "XLL: cross build with -Werror"
XLL_SECONDS=$SECONDS
xll_require
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-quad-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_quad_capi.a"
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_quad.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
printf "XLL cross build: %s seconds\n" "$((SECONDS - XLL_SECONDS))"
step "XLL: clang-tidy and cppcheck"
XLL_SECONDS=$SECONDS
require_tool clang-tidy; require_tool cppcheck
XLL_INCLUDE=$($XLL_CC -print-sysroot)/include
[ -d "$XLL_INCLUDE/windows" ] || XLL_INCLUDE=/usr/x86_64-w64-mingw32/include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
printf "XLL lint: %s seconds\n" "$((SECONDS - XLL_SECONDS))"
step "XLL: UDF harness under wine"
XLL_SECONDS=$SECONDS
require_tool wine
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --features catalog --example catalog_results > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime target/xll/tmp
chmod 700 target/xll/runtime
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" XDG_RUNTIME_DIR="$PWD/target/xll/runtime" TMPDIR="$PWD/target/xll/tmp" TMP="$PWD/target/xll/tmp" TEMP="$PWD/target/xll/tmp" wine target/xll/harness.exe target/xll/ricemath_quad.xll target/xll/fixture_results.tsv tests/fixtures

printf "XLL Wine harness: %s seconds\n" "$((SECONDS - XLL_SECONDS))"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
for tool in mh_style mh_lint mh_metric octave mkoctfile gcc clang-tidy cppcheck; do
  command -v "$tool" >/dev/null 2>&1 || fail "MATLAB: missing required tool $tool"
done
if grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^[:space:]]|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);'; then
  fail "MATLAB: lint exception needs a reason"
fi
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab
  else "$tool" --brief matlab; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_SYSTEM=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$MATLAB_SYSTEM" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYSTEM"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC -I"$MATLAB_SYSTEM" -i"$MATLAB_SYSTEM" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-quad-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex $MATLAB_INC matlab/src/mex_core.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_quad_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-quad-wasm --example catalog_results --features catalog -- --perl-replay > target/matlab/fixture_results.tsv
RICEMATH_QUAD_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "user-facing text: no plan rows, task names or private file names"
python3 -I tools/check_user_text.py

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
