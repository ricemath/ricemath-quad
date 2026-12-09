"""Check .github/workflows/npm.yml: tag rules, dry run, environment, sha pins.

Standard library only. Usage: check_npm_workflow.py --self-test | FILE
"""

import re
import sys
from pathlib import Path

PUBLISH = re.compile(r"\bnpm publish\b")
TAG_RUN_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
SHA_PIN = re.compile(r"@[0-9a-fA-F]{40}$")
JOB = re.compile(r"^  ([A-Za-z][\w-]*):\s*$")
TAGS = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")


def job_owner(lines):
    """Map each 1-based line number to the job key that holds it, or None."""
    owner, current, in_jobs = {}, None, False
    for number, line in enumerate(lines, 1):
        in_jobs = in_jobs or line == "jobs:"
        match = JOB.match(line) if in_jobs else None
        current = match.group(1) if match else current
        owner[number] = current
    return owner


def tag_problems(lines):
    for number, line in enumerate(lines, 1):
        match = TAGS.match(line)
        if match:
            tags = [t.strip().strip("'\"") for t in match.group(1).split(",")]
            return [] if tags == ["npm-v*"] else [(number, "tag pattern is not npm-v*")]
    return [(1, "tag pattern is not npm-v* (no push tags line)")]


def publish_problems(lines):
    owner = job_owner(lines)
    problems = []
    for number, line in enumerate(lines, 1):
        skip = line.lstrip().startswith("#") or re.match(r"^\s*(?:-\s*)?name:", line)
        if skip or not PUBLISH.search(line) or "--dry-run" in line:
            continue
        job = owner[number]
        block = [text for n, text in enumerate(lines, 1) if job and owner[n] == job]
        if TAG_RUN_IF not in block:
            problems.append((number, f"npm publish without --dry-run can run on "
                                     f"workflow_dispatch: job {job} has no tag-only if"))
        if "    environment: npm" not in block:
            problems.append((number, f"publish has no environment: npm (job {job})"))
    return problems


def action_problems(lines):
    return [(n, "action is not pinned by a 40-character commit sha")
            for n, line in enumerate(lines, 1)
            if (m := USES.match(line)) and not SHA_PIN.search(m.group(1))]


def check(text, name):
    """Return 'file:line: rule' problems. An empty list means the file passes."""
    lines = text.splitlines()
    found = tag_problems(lines) + publish_problems(lines) + action_problems(lines)
    if "require('./package.json').version" not in text or "npm-v$version" not in text:
        found.append((1, "tag/version check is missing (tag must be npm-v + package.json version)"))
    return [f"{name}:{number}: {rule}" for number, rule in found]


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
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
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm publish --provenance --access public
"""

CASES = [
    ("publish without tag-only if can run on workflow_dispatch",
     [(TAG_RUN_IF + "\n", "")], "can run on workflow_dispatch"),
    ("publish without environment npm",
     [("    environment: npm\n", "")], "no environment: npm"),
    ("tag pattern is not npm-v*",
     [("tags: ['npm-v*']", "tags: ['v*']")], "tag pattern is not npm-v*"),
    ("tag/version check missing",
     [('test "$TAG" = "npm-v$version"', "true")], "tag/version check is missing"),
    ("action not pinned by a 40-character sha",
     [("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4")],
     "not pinned by a 40-character commit sha"),
]


def case_failure(title, edits, rule):
    text = GOOD
    for old, new in edits:
        if old not in text:
            return f"{title}: edit target not found: {old!r}"
        text = text.replace(old, new, 1)
    problems = check(text, "case")
    matching = [p for p in problems if rule in p]
    if not matching:
        return f"{title}: expected rule {rule!r}, got {problems}"
    if not re.match(r"^case:\d+: ", matching[0]):
        return f"{title}: problem has no line number: {matching[0]}"
    return None


def self_test():
    failures = [f for f in [case_failure(*case) for case in CASES] if f]
    if check(GOOD, "good"):
        failures.insert(0, f"good sample failed: {check(GOOD, 'good')}")
    for failure in failures:
        print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py [--self-test] FILE", file=sys.stderr)
        return 2
    problems = check(Path(argv[0]).read_text(encoding="utf-8"), argv[0])
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
