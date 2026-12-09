# pyrmathquad wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
Each wheel has the Python tag `cp311` and the ABI tag `abi3`.
It works with CPython 3.11 and later.

| Runner | CPU | Platform tag |
|---|---|---|
| `ubuntu-24.04` | x86_64 | `manylinux_<version>_x86_64` |
| `ubuntu-24.04-arm` | aarch64 | `manylinux_<version>_aarch64` |
| `macos-15-intel` | x86_64 | `macosx_<version>_x86_64` |
| `macos-15` | arm64 | `macosx_<version>_arm64` |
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
The job keeps the wheel as a workflow artifact with the name `wheels-<name>`.

## How a release is made

The workflow builds the wheels and publishes them to PyPI when you push a tag that matches `py-v*`.
The tag `py-v<version>` must name the `version` in `python/pyproject.toml`, for example `py-v0.1.0` for version `0.1.0`.
The Rust tag `v*` does not start the workflow.
A run that you start by hand (`workflow_dispatch`) builds the wheels only.

The job `publish` runs after the job `wheels`.
It uses PyPI trusted publishing, with no token and no secret.
It stops with an error if the version and the tag differ, or if a file in `dist` does not start with `pyrmathquad-`.
Read [the release steps](python-release.md) for the full procedure.
