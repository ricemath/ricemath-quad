#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a missing library, when ctypes loads it in process, then LibraryNotFoundError is raised."""

from pathlib import Path

import pytest
from ricemath_quad import LibraryNotFoundError
from ricemath_quad import _native as native


def test_missing_library_raises(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an override naming no file, when load runs, then the error names the path."""
    missing = tmp_path / "missing.so"
    monkeypatch.setenv("RICEMATH_QUAD_LIB", str(missing))
    with pytest.raises(LibraryNotFoundError, match="missing.so") as caught:
        native.load()
    assert isinstance(caught.value, OSError)
    assert isinstance(caught.value.__cause__, OSError)
