# Copyright (c) 2026 Kevin J. Rice
"""Given a header with one more C function, when keep.rs is checked, then it is not current."""

import importlib.util
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("gen_keep", ROOT / "tools/gen_keep.py")
assert SPEC is not None
assert SPEC.loader is not None
gen_keep = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gen_keep)


def main() -> None:
    """Check the current tree, then a copy whose header has a new function."""
    assert gen_keep.current(ROOT), "keep.rs is not current"
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name in (gen_keep.HEADER, gen_keep.CATALOG, gen_keep.TARGET):
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text((ROOT / name).read_text())
        header = root / gen_keep.HEADER
        header.write_text(header.read_text() + "\nint32_t rm_quad_new_function(void);\n")
        assert not gen_keep.current(root), "a new C function must make the check fail"
    print("gen_keep check: ok")


main()
