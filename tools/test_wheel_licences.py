# Copyright (c) 2026 Kevin J. Rice
"""Checks the licence files of the wheels.

Every step that runs `maturin build` in a workflow stages the licence files first, and every job
that builds wheels checks its wheels before the upload. A changed copy of the workflow text is
refused. Also checks the check script on a wheel with a right copy, a changed copy and no copy.
Run by tools/gate.sh with: python3 -I tools/test_wheel_licences.py
"""

import importlib.util
import pathlib
import sys
import tempfile
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools" / "python"
WORKFLOWS = ROOT / ".github" / "workflows"

_SPEC = importlib.util.spec_from_file_location(
    "check_wheel_licences", TOOLS / "check_wheel_licences.py"
)
if _SPEC is None or _SPEC.loader is None:
    sys.exit("test_wheel_licences: cannot load tools/python/check_wheel_licences.py")
check_wheel_licences = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(check_wheel_licences)

STAGE = "tools/python/stage_licences.sh"
CHECK = "tools/python/check_wheel_licences.py"
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def fail(message: str) -> None:
    """Stop the test with a message."""
    sys.exit(f"test_wheel_licences: {message}")


def steps_of(text: str) -> list[str]:
    """Split the text of a workflow into its steps: each step starts with `      - `."""
    chunks: list[str] = []
    for line in text.splitlines():
        if (
            line.startswith("      - ")
            or line.startswith("  ")
            and not line.startswith("   ")
        ):
            chunks.append(line + "\n")
        elif chunks:
            chunks[-1] += line + "\n"
    return chunks


def jobs_of(text: str) -> dict[str, str]:
    """Return the text of each job of a workflow, keyed by the job name."""
    _, _, rest = text.partition("\njobs:\n")
    jobs: dict[str, str] = {}
    current = None
    for line in rest.splitlines():
        if (
            line.startswith("  ")
            and not line.startswith("   ")
            and line.strip().endswith(":")
        ):
            current = line.strip()[:-1]
            jobs[current] = ""
        if current is not None:
            jobs[current] += line + "\n"
    return jobs


def find_problems(text: str) -> list[str]:
    """Return the problems of one workflow text; an empty list means it is right."""
    problems = [
        "a step runs maturin build without " + STAGE
        for step in steps_of(text)
        if "maturin build" in step and STAGE not in step
    ]
    for name, body in jobs_of(text).items():
        if "maturin build" not in body:
            continue
        if CHECK not in body:
            problems.append(f"job {name} builds wheels without " + CHECK)
            continue
        if "upload-artifact" in body and body.index(CHECK) > body.index(
            "upload-artifact"
        ):
            problems.append(f"job {name} checks its wheels after the upload")
    return problems


def make_wheel(folder: pathlib.Path, texts: dict[str, bytes]) -> pathlib.Path:
    """Write a wheel with the given licence texts under the dist-info licenses folder."""
    path = folder / "pkg-0.1-py3-none-any.whl"
    with zipfile.ZipFile(path, "w") as wheel:
        wheel.writestr("pkg/__init__.py", b"")
        for name, data in texts.items():
            wheel.writestr(f"pkg-0.1.dist-info/licenses/{name}", data)
    return path


def test_workflows() -> None:
    """Given the real workflows, each maturin build step stages and each wheel job checks."""
    checked = 0
    for path in sorted(WORKFLOWS.glob("*wheels*.yml")):
        text = path.read_text(encoding="utf-8")
        if "maturin build" not in text:
            continue
        checked += 1
        problems = find_problems(text)
        if problems:
            fail(f"{path.name}: " + "; ".join(problems))
    if checked == 0:
        fail("no wheel workflow found")
    print(f"test_wheel_licences: {checked} wheel workflow(s) stage and check")


def test_changed_copy_is_refused() -> None:
    """Given a copy of wheels.yml with the stage or the check removed, the test refuses it."""
    text = (WORKFLOWS / "wheels.yml").read_text(encoding="utf-8")
    no_stage = text.replace(f"bash {STAGE}\n", "", 1)
    no_check = "".join(line for line in text.splitlines(True) if CHECK not in line)
    if not any(STAGE in step and "maturin build" in step for step in steps_of(text)):
        fail("the real workflow has no staging step")
    if not find_problems(no_stage):
        fail("a step without the staging call was not refused")
    if not find_problems(no_check):
        fail("a job without the check call was not refused")
    print(
        "test_wheel_licences: a copy without the staging or the check call is refused"
    )


def test_check_script() -> None:
    """Given wheels with right, changed and missing licence files, the check accepts only right ones."""
    root = check_wheel_licences.ROOT
    right = {name: (root / name).read_bytes() for name in LICENCES}
    crlf = {name: data.replace(b"\n", b"\r\n") for name, data in right.items()}
    changed = right.copy()
    changed["NOTICE"] = right["NOTICE"] + b"changed\n"
    with tempfile.TemporaryDirectory() as tmp:
        folder = pathlib.Path(tmp)
        good = make_wheel(folder, right)
        if check_wheel_licences.wheel_problems(good):
            fail("a wheel with the right licence files was refused")
        good.unlink()
        make_wheel(folder, crlf)
        if check_wheel_licences.folder_problems(folder):
            fail("line ends alone made a right licence file a problem")
        for item in folder.glob("*.whl"):
            item.unlink()
        make_wheel(folder, changed)
        if not check_wheel_licences.folder_problems(folder):
            fail("a changed NOTICE was not refused")
        for item in folder.glob("*.whl"):
            item.unlink()
        make_wheel(folder, {"LICENSE-MIT": right["LICENSE-MIT"]})
        if not check_wheel_licences.folder_problems(folder):
            fail("a wheel with missing licence files was not refused")
    print(
        "test_wheel_licences: the check accepts right copies and refuses changed or missing ones"
    )


if __name__ == "__main__":
    test_workflows()
    test_changed_copy_is_refused()
    test_check_script()
