# Copyright (c) 2026 Kevin J. Rice
"""The error of a missing C library, shared by the pyo3 module and the ctypes layer."""


class LibraryNotFoundError(OSError):
    """The native library could not be loaded."""
