#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Installs the Python source package into a new virtual environment outside the repository,
# with no built C library: the ctypes layer must load the C functions from the pyo3 module file.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
dist=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
archives=("$dist"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || { echo "expected exactly one .tar.gz in $dist" >&2; exit 1; }
work=$(mktemp -d)
trap 'python3 -I -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_QUAD_LIB PYTHONPATH
# The replay test needs the catalog callbacks: build the module with the catalog feature.
export MATURIN_PEP517_ARGS="--features catalog"
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"
if python3 -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install -q --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program here: build the wheel from the unpacked archive.
  mkdir "$work/src"
  python3 -I -c "import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter='data')" "${archives[0]}" "$work/src"
  (cd "$work/src"/* && CARGO_TARGET_DIR="$work/target" maturin build --release --offline --features catalog -i python3 --out "$work/wheels")
  "$py" -m pip install -q --no-deps --no-index "$work"/wheels/*.whl
fi
mkdir "$work/run"
cd "$work/run"
"$py" -I - <<'PYTHON'
import importlib.util
from pathlib import Path

import pyrmathquad
import pyrmathquad._native as native

spec = importlib.util.find_spec("pyrmathquad._native_pyo3")
assert spec is not None and spec.origin, "pyo3 module not found"
package = Path(pyrmathquad.__file__).resolve().parent
assert not (package / "_lib").exists(), "_lib/ exists in the install"
assert native.lib._name == spec.origin, f"ctypes loaded {native.lib._name}, not {spec.origin}"
print("sdist install: the ctypes layer loaded", spec.origin)
PYTHON
RICEMATH_QUAD_CATALOG="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$root/python/pyo3/tests/test_replay.py"
