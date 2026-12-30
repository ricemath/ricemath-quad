"""Print the state of the GIL before and after the import of the package, as JSON, in a fresh process."""

import importlib
import json
import sys
import sysconfig


def compare(*, before: bool, after: bool, free_threaded: bool) -> str | None:
    """Return the fault of a pair of GIL states, or None when the pair is right."""
    if free_threaded and (before or after):
        return f"free-threaded Python, but the GIL is on: before {before}, after {after}"
    if before != after:
        return f"the import changed the GIL: before {before}, after {after}"
    return None


def main() -> None:
    """Read the state, import the package, read the state again, and print both."""
    before = sys._is_gil_enabled()  # noqa: SLF001
    importlib.import_module("pyrmathquad")
    after = sys._is_gil_enabled()  # noqa: SLF001
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    print(json.dumps({"before": before, "after": after, "free_threaded": free}))


if __name__ == "__main__":
    main()
