"""Given a fresh process, when the package is imported, then the import does not turn the GIL on."""

import json
import os
import subprocess
import sys
from pathlib import Path

import pyrmathquad
import pytest
from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_the_gil_state() -> None:
    """The two values are the same, and both are False in a free-threaded Python."""
    package = str(Path(pyrmathquad.__file__).resolve().parent.parent)
    path = os.pathsep.join([package, str(PROBE.parent)])
    done = subprocess.run(
        [sys.executable, "-c", "import gil_probe; gil_probe.main()"],
        env={**os.environ, "PYTHONPATH": path},
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    seen = json.loads(done.stdout.splitlines()[-1])
    assert (
        compare(before=seen["before"], after=seen["after"], free_threaded=seen["free_threaded"])
        is None
    )
    if seen["free_threaded"]:
        assert seen["before"] is False
        assert seen["after"] is False


@pytest.mark.parametrize(
    ("before", "after", "free"),
    [(False, True, False), (True, False, False), (False, True, True), (True, True, True)],
)
def test_compare_finds_a_wrong_pair(*, before: bool, after: bool, free: bool) -> None:
    """A wrong pair gives a fault text."""
    assert compare(before=before, after=after, free_threaded=free)


def test_compare_accepts_a_right_pair() -> None:
    """The same values, or two False values in a free-threaded Python, give no fault."""
    assert compare(before=True, after=True, free_threaded=False) is None
    assert compare(before=False, after=False, free_threaded=True) is None
