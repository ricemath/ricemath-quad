"""Gate check of workflow action pins (standard library only, no network).

Usage: python3 -I tools/check_action_pins.py [--self-test]

Every `uses: owner/repo@<ref>` line in .github/workflows/*.yml must pin <ref> to a full
40-character lowercase hex commit. The known-bad commit of pypa/gh-action-pypi-publish
(it does not exist upstream, so the publish job fails with "manifest unknown") must not
appear in any workflow. A failure names the file and the line.
"""

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOWS = ".github/workflows"

# The commit that does not exist in pypa/gh-action-pypi-publish; the real v1.14.3 is 7245906f.
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"

USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for one workflow file; name is used in the messages."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{number}: pins {BAD_PYPI_PIN}, which does not exist; "
                f"use {GOOD_PYPI_PIN} (v1.14.3)"
            )
            continue
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1).strip("'\"")
        if target.startswith(("./", "docker://")) or "@" not in target:
            continue
        ref = target.split("@", 1)[1]
        if not FULL_SHA.fullmatch(ref):
            errors.append(
                f"{name}:{number}: uses {target} must pin a 40-character lowercase hex commit"
            )
    return errors


def check_root(root: pathlib.Path) -> list[str]:
    """Return the error messages for every workflow file under root."""
    errors = []
    for path in sorted((root / WORKFLOWS).glob("*.yml")):
        errors.extend(check_text(str(path.relative_to(root)), path.read_text()))
    return errors


def self_test() -> None:
    """Check that the bad pin, a short sha and a correct file behave as expected."""
    cases = [
        ("bad pin", f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n", False),
        ("short sha", "      - uses: actions/checkout@1234abc # v4\n", False),
        ("correct file", f"      - uses: {GOOD_PYPI_PIN} # v1.14.3\n", True),
    ]
    for label, body, should_pass in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / WORKFLOWS).mkdir(parents=True)
            (root / WORKFLOWS / "case.yml").write_text("jobs:\n  j:\n" + body)
            errors = check_root(root)
            if (not errors) != should_pass:
                sys.exit(f"check_action_pins self-test failed: {label}: {errors}")
    print("check_action_pins self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check the repository; return the exit status."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    errors = check_root(ROOT)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("workflow action pins: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
