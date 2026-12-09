#!/usr/bin/env python3
"""Check the npm publish workflow (.github/workflows/npm.yml).

Rules:
  - the push trigger is exactly the tag pattern npm-v*;
  - an npm publish without --dry-run runs only in a job that is limited to
    a tag npm-v*, so it can never run on workflow_dispatch;
  - such a publish job runs in the GitHub environment npm;
  - the workflow checks that the tag is npm-v + the package.json version;
  - every action is pinned by a full 40-character commit sha.

Standard library only. Usage:
  check_npm_workflow.py --self-test
  check_npm_workflow.py FILE
"""

import re
import sys
from pathlib import Path

PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"--dry-run\b")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
JOB_KEY = re.compile(r"^  ([A-Za-z][\w-]*):\s*$")
TAG_ONLY_IF = re.compile(
    r"^    if:.*github\.ref_type == 'tag'.*startsWith\(github\.ref_name, 'npm-v'\)"
)


def check(text, name):
    """Return a list of 'file:line: rule' problems. Empty means the file passes."""
    lines = text.splitlines()
    problems = []

    def bad(number, rule):
        problems.append(f"{name}:{number}: {rule}")

    # Trigger: the push tag pattern must be exactly npm-v*.
    for number, line in enumerate(lines, 1):
        match = re.match(r"^\s*tags:\s*\[(.*)\]\s*$", line)
        if match:
            tags = [t.strip().strip("'\"") for t in match.group(1).split(",")]
            if tags != ["npm-v*"]:
                bad(number, "tag pattern is not npm-v*")
            break
    else:
        bad(1, "tag pattern is not npm-v* (no push tags line)")

    # Jobs: map each job name to its line range.
    jobs = {}
    current = None
    for number, line in enumerate(lines, 1):
        if line == "jobs:":
            current = ""
            continue
        if current is None:
            continue
        match = JOB_KEY.match(line)
        if match:
            current = match.group(1)
            jobs[current] = [number, number]
        elif current:
            jobs[current][1] = number

    def job_lines(job):
        start, end = jobs[job]
        return lines[start - 1:end]

    # Publish commands without --dry-run: each must sit in a tag-only job with environment npm.
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not PUBLISH.search(line):
            continue
        if re.match(r"^\s*(?:-\s*)?name:", line):
            continue  # a step name is text, not a command
        if DRY_RUN.search(line):
            continue
        job = next((j for j, (s, e) in jobs.items() if s <= number <= e), None)
        if job is None:
            bad(number, "npm publish without --dry-run is outside any job")
            continue
        block = job_lines(job)
        if not any(TAG_ONLY_IF.match(l) for l in block):
            bad(
                number,
                f"npm publish without --dry-run can run on workflow_dispatch: "
                f"job {job} has no tag-only if (github.ref_type == 'tag' and npm-v)",
            )
        env_index = next(
            (i for i, l in enumerate(block) if re.match(r"^    environment:", l)), None
        )
        in_environment = False
        if env_index is not None:
            if re.match(r"^    environment:\s*npm\s*$", block[env_index]):
                in_environment = True
            elif env_index + 1 < len(block) and re.match(
                r"^      name:\s*npm\s*$", block[env_index + 1]
            ):
                in_environment = True
        if not in_environment:
            bad(number, f"publish has no environment: npm (job {job})")

    # Tag/version check: the workflow reads the version and compares it with the tag.
    text_all = text
    if "require('./package.json').version" not in text_all or "npm-v$version" not in text_all:
        bad(1, "tag/version check is missing (tag must be npm-v + package.json version)")

    # Actions: every uses line is pinned by a full 40-character commit sha.
    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not re.search(r"@[0-9a-fA-F]{40}$", match.group(1)):
            bad(number, "action is not pinned by a 40-character commit sha")

    return problems


GOOD = """name: npm

on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:

permissions:
  contents: read

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check that the tag is npm-v and the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./package.json').version")
          test "$TAG" = "npm-v$version"
      - name: Dry run of the npm publish (manual run)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js

  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

CASES = [
    (
        "publish without tag-only if can run on workflow_dispatch",
        [("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "")],
        "can run on workflow_dispatch",
    ),
    (
        "publish without environment npm",
        [("    environment: npm\n", "")],
        "no environment: npm",
    ),
    (
        "tag pattern is not npm-v*",
        [("tags: ['npm-v*']", "tags: ['v*']")],
        "tag pattern is not npm-v*",
    ),
    (
        "tag/version check missing",
        [("test \"$TAG\" = \"npm-v$version\"", "true")],
        "tag/version check is missing",
    ),
    (
        "action not pinned by a 40-character sha",
        [("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n      - name", "actions/checkout@v4\n      - name", )],
        "not pinned by a 40-character commit sha",
    ),
]


def self_test():
    failures = []
    good_problems = check(GOOD, "good")
    if good_problems:
        failures.append(f"good sample failed: {good_problems}")
    for title, edits, rule in CASES:
        text = GOOD
        for old, new in edits:
            if old not in text:
                failures.append(f"{title}: edit target not found: {old!r}")
                break
            text = text.replace(old, new, 1)
        problems = check(text, "case")
        matching = [p for p in problems if rule in p]
        if not matching:
            failures.append(f"{title}: expected rule {rule!r}, got {problems}")
        elif not re.match(r"^case:\d+: ", matching[0]):
            failures.append(f"{title}: problem has no line number: {matching[0]}")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py [--self-test] FILE", file=sys.stderr)
        return 2
    path = Path(argv[0])
    problems = check(path.read_text(encoding="utf-8"), str(path))
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
