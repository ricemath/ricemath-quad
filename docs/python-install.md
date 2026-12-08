# Install pyrmathquad

## Install from PyPI

Run this command:

```sh
pip install pyrmathquad
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheel has the tag `cp311-abi3`.
One wheel for each platform works with Python 3.11 and with all later versions.
The wheel has no runtime dependency.
The wheel holds the compiled pyo3 module, so you need no compiler.
See [the wheel notes](python-wheels.md) for the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathquad
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathquad
```

## Check the install

Run this program:

```python
import pyrmathquad as quad

result = quad.qags(lambda x: x * x, 0.0, 1.0)
print(f"value: {result.value:.12f}")
```

The program prints `value: 0.333333333333`.

## When no wheel matches your platform

Build the wheel from a checkout of the repository.
You need the Rust toolchain and maturin.
The file `rust-toolchain.toml` selects the `stable` channel with the components `clippy` and `rustfmt`.
The pyo3 package needs Rust 1.85 or later (`rust-version` in `python/pyo3/Cargo.toml`).

This is the build command of the wheel step in `tools/gate.sh`.
Run it in the root folder of the checkout:

```sh
(cd python && CARGO_TARGET_DIR="$PWD/../target/wheel-build" CARGO_BUILD_JOBS=2 maturin build --offline --locked --release -i python3 -o ../target/wheels)
```

Then install the wheel from the folder `target/wheels`:

```sh
pip install target/wheels/pyrmathquad-*.whl
```

## Use a C library that you built

A source checkout without the compiled module uses the ctypes layer.
The ctypes layer loads a C library.
Build the C library in the root folder of the checkout:

```sh
cargo build --release -p ricemath-quad-capi
```

The environment variable `RICEMATH_QUAD_LIB` gives the path of a C library.
The package loads this file and ignores all other libraries.
Without the variable, the package looks for the library in this order:

1. The folder `_lib` in the package folder (a wheel can have the library there).
2. The folder `target/release` in the checkout.

On Linux, the second place is the file `target/release/libricemath_quad_capi.so`.
The package must be on the Python import path.
Set `PYTHONPATH=python` in a checkout.

If the package finds no library, the import raises `LibraryNotFoundError`.
This class is an `OSError`.
The message names the variable, the wheel library path and the checkout library path.
The error of the system is the `__cause__` of the exception.
The message has this form:

```text
LibraryNotFoundError: Cannot load RICEMATH_QUAD_LIB=None; wheel library: <wheel library path>; repository library: <checkout library path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathquad
```
