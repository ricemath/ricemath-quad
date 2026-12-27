#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/build_sdist.sh <output folder>
# Builds the Python source package in python/. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE
# from the root crate, so copies in python/ make it stop ("already added"). This script moves any
# such copies out of python/ for the build and puts them back on exit, also after a failure.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 <output folder>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
hold=$(mktemp -d)
moved=()
restore() {
  local name
  for name in "${moved[@]+"${moved[@]}"}"; do
    mv -f "$hold/$name" "$root/python/$name"
  done
  rmdir "$hold" 2>/dev/null || true
}
trap restore EXIT
for name in "${licences[@]}"; do
  if [ -e "$root/python/$name" ]; then
    mv "$root/python/$name" "$hold/$name"
    moved+=("$name")
  fi
done
cd "$root/python"
"${MATURIN:-maturin}" sdist --out "$out"
