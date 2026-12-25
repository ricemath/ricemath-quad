# Copyright (c) 2026 Kevin J. Rice
"""Given the replay rows, when four threads run them, then each result has the serial bits."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
from unittest import TestCase

from test_threads import catalog as replay_catalog
from test_threads import replay_work, snapshot

catalog = replay_catalog
expect = TestCase().assertTrue
THREADS = 4


def test_four_threads_equal_one_thread(catalog: tuple[dict, list]) -> None:
    """Given replay rows, when 4 threads run all rows, then each result equals the serial one."""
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
    """Given the GIL state is known, when the package is imported again, then it is unchanged."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = check() if check else None
    importlib.import_module("pyrmathquad")
    importlib.import_module("pyrmathquad._native_pyo3")
    if before is False and check is not None:
        expect(check() is False, "the import turned the GIL on")
