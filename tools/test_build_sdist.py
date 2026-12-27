"""Checks the source-package build.

Copies of the licence files in python/ must not stop maturin, the archive must hold each
licence file once at its root, the copies must be back afterwards, and no workflow job may
run `maturin sdist` directly (the job calls tools/python/build_sdist.sh).
Run by tools/gate.sh with: python3 -I tools/test_build_sdist.py
"""

import os
import pathlib
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
SCRIPT = ROOT / "tools" / "python" / "build_sdist.sh"
WORKFLOWS = ROOT / ".github" / "workflows"


def fail(message: str) -> None:
    """Stop the test with a message."""
    sys.exit(f"test_build_sdist: {message}")


def run_script(
    out: pathlib.Path, env: dict[str, str] | None = None
) -> subprocess.CompletedProcess[str]:
    """Run the build script with a fixed argv list and no shell."""
    run_tool = subprocess.run  # fixed argv list, no shell; only the output folder varies
    return run_tool(
        ["bash", str(SCRIPT), str(out)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env=env,
        check=False,
    )


def add_copies() -> list[pathlib.Path]:
    """Copy the licence files into python/ where they are missing; return the new paths."""
    copies = []
    for name in LICENCES:
        target = ROOT / "python" / name
        if not target.exists():
            shutil.copyfile(ROOT / name, target)
            copies.append(target)
    return copies


def remove_copies(copies: list[pathlib.Path]) -> None:
    """Delete the copies this test made."""
    for path in copies:
        if path.exists():
            path.unlink()


def archive_root_counts(out: pathlib.Path) -> dict[str, int]:
    """Count how often each licence file appears at the root of the one archive in out."""
    archives = sorted(out.glob("*.tar.gz"))
    if len(archives) != 1:
        fail(f"expected one archive, found {[str(a) for a in archives]}")
    with tarfile.open(archives[0]) as archive:
        names = [n.split("/", 1)[1] for n in archive.getnames() if "/" in n]
    return {name: names.count(name) for name in LICENCES}


def test_copies_present_builds_and_restores() -> None:
    """Given copies of the three licence files in python/, the script builds and restores them."""
    copies = add_copies()
    try:
        before = {name: (ROOT / "python" / name).read_bytes() for name in LICENCES}
        out = pathlib.Path(tempfile.mkdtemp(prefix="sdist-test-"))
        try:
            result = run_script(out)
            if result.returncode != 0:
                fail(f"script exited {result.returncode}: {result.stderr[-2000:]}")
            for name, count in archive_root_counts(out).items():
                if count != 1:
                    fail(f"{name} appears {count} times at the archive root")
            for name in LICENCES:
                path = ROOT / "python" / name
                if not path.is_file():
                    fail(f"{name} was not put back in python/")
                if path.read_bytes() != before[name]:
                    fail(f"{name} in python/ changed")
        finally:
            shutil.rmtree(out, ignore_errors=True)
    finally:
        remove_copies(copies)
    print(
        "test_build_sdist: copies present: exit 0, one copy of each licence file in the "
        "archive, copies restored"
    )


def test_copies_restored_after_failure() -> None:
    """Given copies in python/ and a failing maturin, the copies are still restored."""
    copies = add_copies()
    try:
        fake = pathlib.Path(tempfile.mkdtemp(prefix="fake-maturin-"))
        fake_bin = fake / "maturin"
        fake_bin.write_text("#!/usr/bin/env bash\nexit 3\n", encoding="utf-8")
        fake_bin.chmod(0o755)
        out = pathlib.Path(tempfile.mkdtemp(prefix="sdist-test-"))
        try:
            result = run_script(out, env=os.environ | {"MATURIN": str(fake_bin)})
            if result.returncode == 0:
                fail("script exited 0 although maturin failed")
            for name in LICENCES:
                if not (ROOT / "python" / name).is_file():
                    fail(f"{name} was not put back in python/ after a failure")
        finally:
            shutil.rmtree(out, ignore_errors=True)
            shutil.rmtree(fake, ignore_errors=True)
    finally:
        remove_copies(copies)
    print("test_build_sdist: maturin failure: exit non-zero and the copies are restored")


def test_no_workflow_runs_maturin_sdist_directly() -> None:
    """Given every workflow file, no line runs maturin sdist and the sdist job calls the script."""
    workflows = sorted(WORKFLOWS.glob("*.yml"))
    if not workflows:
        fail("no workflow files found")
    for path in workflows:
        text = path.read_text(encoding="utf-8")
        for number, line in enumerate(text.splitlines(), 1):
            if "maturin" in line and " sdist" in line:
                fail(f"{path.name}:{number} runs maturin sdist directly")
    wheels = (WORKFLOWS / "wheels.yml").read_text(encoding="utf-8")
    _, marker, rest = wheels.partition("\n  sdist:")
    if not marker:
        fail("wheels.yml has no sdist job")
    body = rest.split("\n  freethreaded:", 1)[0]
    if "tools/python/build_sdist.sh" not in body:
        fail("the sdist job does not call tools/python/build_sdist.sh")
    if any(f"cp {name}" in body for name in LICENCES):
        fail("the sdist job copies a licence file into python/")
    print(
        "test_build_sdist: no workflow runs maturin sdist directly; the sdist job calls the script"
    )


if __name__ == "__main__":
    test_no_workflow_runs_maturin_sdist_directly()
    test_copies_present_builds_and_restores()
    test_copies_restored_after_failure()
    print("test_build_sdist: all checks passed")
