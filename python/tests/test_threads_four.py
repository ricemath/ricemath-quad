#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the replay rows, when four threads run them, then each result has the serial bits."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
from unittest import TestCase

from test_threads import replay_work, snapshot
from test_threads import catalog as replay_catalog

catalog = replay_catalog
expect = TestCase().assertTrue
THREADS = 4


def test_four_threads_equal_one_thread(catalog: tuple[dict, list]) -> None:
    """Given the replay rows, when 4 threads each run all rows, then every result equals the serial one."""
    work = replay_work(catalog)
    serial = [snapshot(*job) for job in work]
    expect(work)
    barrier = Barrier(THREADS)

    def run_all() -> list[tuple]:
        barrier.wait(timeout=30)
        return [snapshot(*job) for job in work]

    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        futures = [pool.submit(run_all) for _ in range(THREADS)]
        results = [future.result() for future in futures]
    expect(all(result == serial for result in results))


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathquad\n"
        "if before is False:\n"
        "    assert check() is False, 'import turned the GIL on'\n"
    )
    done = subprocess.run([sys.executable, "-X", "gil=0", "-c", code], capture_output=True, text=True, check=False)
    # An interpreter without free threading ignores the option; the child still must not fail.
    expect(done.returncode == 0, done.stderr)
