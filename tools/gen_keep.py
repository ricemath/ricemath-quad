# Copyright (c) 2026 Kevin J. Rice
"""Write python/pyo3/src/keep.rs from the C header, or check that the file is current.

Usage: python3 -I tools/gen_keep.py [--check]

The pyo3 module links the capi crate as a Rust library. The linker drops unused exports, so
keep.rs holds one pointer to every exported C function. The names come from the header.
Standard library only.
"""

import re
import sys
from pathlib import Path

HEADER = Path("capi/include/ricemath_quad.h")
CATALOG = Path("capi/src/catalog.rs")
TARGET = Path("python/pyo3/src/keep.rs")
PREFIX = "    AtomicPtr::new(ricemath_quad_capi::"


def names(text: str) -> list[str]:
    """Return the sorted names of the rm_ functions declared in the header text."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    text = re.sub(r"^\s*#[^\n]*", " ", text, flags=re.MULTILINE)
    found = set(re.findall(r"\b(rm_[a-z0-9_]+)\s*\(", text))
    # A function-pointer typedef such as rm_quad_fn is not a declaration of a function.
    typedefs = set(re.findall(r"typedef[^;]*?\(\s*\*\s*(rm_[a-z0-9_]+)\s*\)", text))
    return sorted(found - typedefs)


def catalog_names(text: str) -> list[str]:
    """Return the sorted names of the exported functions of the catalog module (test feature)."""
    return sorted(set(re.findall(r'pub (?:unsafe )?extern "C" fn (rm_[a-z0-9_]+)', text)))


def render(functions: list[str], catalog: list[str]) -> str:
    """Return the text of keep.rs for the given function names."""
    items = "\n".join(f"{PREFIX}{n} as *mut ())," for n in functions)
    extra = "\n".join(f"{PREFIX}catalog::{n} as *mut ())," for n in catalog)
    return (
        "//! Pointers to every exported C function, so the linker keeps them in the module file.\n"
        "//! Made by `tools/gen_keep.py` from `capi/include/ricemath_quad.h`. "
        "Do not edit by hand.\n"
        "use core::sync::atomic::AtomicPtr;\n\n"
        "/// One pointer for each exported C function.\n"
        "#[used]\n"
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = "
        f"[\n{items}\n];\n\n"
        "/// The test callbacks of the catalog feature (replay test, through ctypes).\n"
        '#[cfg(feature = "catalog")]\n'
        "#[used]\n"
        f"pub(crate) static KEEP_CATALOG: [AtomicPtr<()>; {len(catalog)}] = [\n{extra}\n];\n"
    )


def current(root: Path) -> bool:
    """Return True when keep.rs under root is what the header and the catalog module give."""
    text = render(names((root / HEADER).read_text()), catalog_names((root / CATALOG).read_text()))
    return (root / TARGET).is_file() and (root / TARGET).read_text() == text


def main() -> int:
    """Write the file, or with --check compare it."""
    if "--check" in sys.argv[1:]:
        if not current(Path()):
            print(f"{TARGET} is not current: run python3 -I tools/gen_keep.py", file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(render(names(HEADER.read_text()), catalog_names(CATALOG.read_text())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
