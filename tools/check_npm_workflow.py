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
# The tag must be compared with "npm-v" + version, as a real comparison (= or !=).
TAG_COMPARE = re.compile(r'"\$TAG"\s*(?:=|!=)\s*"npm-v\$')
TAG_RULE = "tag/version check is missing: tag must be npm-v + package.json version"
Problem = tuple[int, str]


def job_owner(lines: list[str]) -> dict[int, str | None]:
    """Map each 1-based line number to the job key that holds it, or None."""
    owner: dict[int, str | None] = {}
    current, in_jobs = None, False
    for number, line in enumerate(lines, 1):
        in_jobs = in_jobs or line == "jobs:"
        match = JOB.match(line) if in_jobs else None
        current = match.group(1) if match else current
        owner[number] = current
    return owner


def tag_problems(lines: list[str]) -> list[Problem]:
    """Return problems with the push tag pattern, which must be npm-v*."""
    for number, line in enumerate(lines, 1):
        match = TAGS.match(line)
        if match:
            tags = [t.strip().strip("'\"") for t in match.group(1).split(",")]
            return [] if tags == ["npm-v*"] else [(number, "tag pattern is not npm-v*")]
    return [(1, "tag pattern is not npm-v* (no push tags line)")]


def publish_problems(lines: list[str]) -> list[Problem]:
    """Return problems with each real npm publish: tag-only job and environment npm."""
    owner = job_owner(lines)
    problems: list[Problem] = []
    for number, line in enumerate(lines, 1):
        skip = line.lstrip().startswith("#") or re.match(r"^\s*(?:-\s*)?name:", line)
        if skip or not PUBLISH.search(line) or "--dry-run" in line:
            continue
        job = owner[number]
        block = [text for n, text in enumerate(lines, 1) if job and owner[n] == job]
        if TAG_RUN_IF not in block:
            rule = "publish can run on workflow_dispatch: job {} has no tag-only if"
            problems.append((number, rule.format(job)))
        if "    environment: npm" not in block:
            problems.append((number, "publish has no environment: npm (job {})".format(job)))
    return problems


def action_problems(lines: list[str]) -> list[Problem]:
    """Return problems with actions that are not pinned by a 40-character sha."""
    return [(n, "action is not pinned by a 40-character commit sha")
            for n, line in enumerate(lines, 1)
            if (m := USES.match(line)) and not SHA_PIN.search(m.group(1))]


def check(text: str, name: str) -> list[str]:
    """Return 'file:line: rule' problems. An empty list means the file passes."""
    lines = text.splitlines()
    found = tag_problems(lines) + publish_problems(lines) + action_problems(lines)
    if not TAG_COMPARE.search(text) or "require('./package.json').version" not in text:
        found.append((1, TAG_RULE))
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
      - if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: test "$TAG" = "npm-v$(node -p "require('./package.json').version")"
      - if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm publish --provenance --access public
"""

SHA = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"
CASES = [  # (title, [(old, new)], expected rule text)
    ("publish without tag-only if", [(TAG_RUN_IF + "\n", "")], "can run on workflow_dispatch"),
    ("publish without environment npm", [("    environment: npm\n", "")], "no environment: npm"),
    ("tag pattern not npm-v*", [("tags: ['npm-v*']", "tags: ['v*']")], "tag pattern is not npm-v*"),
    ("tag/version check missing", [('run: test "$TAG"', "run: test 1")], "tag/version check"),
    ("action not sha-pinned", [(SHA, "actions/checkout@v4")], "not pinned by a 40-character"),
]


def case_failure(title: str, edits: list[tuple[str, str]], rule: str) -> str | None:
    """Apply the edits to GOOD and return a failure text, or None when the rule is named."""
    text = GOOD
    for old, new in edits:
        if old not in text:
            return f"{title}: edit target not found: {old!r}"
        text = text.replace(old, new, 1)
    matching = [p for p in check(text, "case") if rule in p]
    if not matching or not re.match(r"^case:\d+: ", matching[0]):
        return f"{title}: expected a numbered {rule!r} problem"
    return None


def self_test() -> int:
    """Run the good sample and each failure case; return the exit code."""
    failures = [f for f in (case_failure(*case) for case in CASES) if f]
    if check(GOOD, "good"):
        failures.insert(0, f"good sample failed: {check(GOOD, 'good')}")
    for failure in failures:
        print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Check one file, or run the self-test with --self-test."""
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
