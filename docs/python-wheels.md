# pyrmathquad wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
Each wheel has the Python tag `cp311` and the ABI tag `abi3`.
It works with CPython 3.11 and later.

| Runner | CPU | Platform tag |
|---|---|---|
| `ubuntu-24.04` | x86_64 | `manylinux_<version>_x86_64` |
| `ubuntu-24.04-arm` | aarch64 | `manylinux_<version>_aarch64` |
| `macos-13` | x86_64 | `macosx_<version>_x86_64` |
| `macos-14` | arm64 | `macosx_<version>_arm64` |
| `windows-2022` | x64 | `win_amd64` |

The workflow sets `manylinux: auto` for the Linux wheels and `manylinux: "off"` for the other wheels.
The workflow sets no minimum glibc version and no minimum macOS version.
No musllinux wheel and no 32-bit wheel is built.
The workflow builds no source distribution.

## What is inside a wheel

The wheel has these parts:

- The compiled pyo3 module `pyrmathquad/_native_pyo3.abi3.so`.
- The Python files `__init__.py`, `_errors.py`, `_missing.py`, `_rules.py` and `_sampled.py`.
- The ctypes layer `_native.py`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`, and the marker file `py.typed`.

The wheel has no C library.
The ctypes layer loads a C library only when the compiled module is absent.
The wheel has no runtime dependency (`dependencies = []`).
The compiled module has the extension `.abi3.so` on Linux.
Read [the notes for Python users](python-notes.md) to see which layer runs the functions.

## How the workflow tests a wheel

Each job builds the wheel with maturin and installs it.
Then the job imports `pyrmathquad` and checks that `pyrmathquad._backend` is the compiled module.
It runs the replay test and the parity test with pytest.
The job keeps the wheel as a workflow artifact with the name `pyrmathquad-wheel-<name>`.

## How a release starts

The workflow runs when a tag that matches `v*` is pushed.
It also runs when you start it by hand (`workflow_dispatch`).
The workflow has read access to the repository contents only (`permissions: contents: read`).
It has no upload step to a package index.
