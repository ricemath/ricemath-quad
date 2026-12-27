#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/stage_licences.sh   (works from any folder; it finds the repository root)
# Copies LICENSE-MIT, LICENSE-APACHE and NOTICE from the repository root into python/, so that
# maturin puts them in the *.dist-info/licenses/ folder of each wheel. maturin gives no error for a
# missing licence file, so this stops when one is missing in the root.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "$root/$name" ] || { echo "stage_licences: missing $root/$name" >&2; exit 1; }
  cp "$root/$name" "$root/python/$name"
done
echo "stage_licences: LICENSE-MIT, LICENSE-APACHE and NOTICE copied into python/"
