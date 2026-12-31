#!/usr/bin/env bash
# Prerequisite check of the gate. Source this file; do not run it.
# gate_check_tools NAME...: print "MISSING TOOL: NAME" for each program that is not on PATH,
# then return 1 when at least one is missing. All missing tools are named in one run.
gate_check_tools() {
  local tool missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  return "$missing"
}
