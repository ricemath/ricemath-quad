"""Print the GIL state before and after the import of the package, as JSON."""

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


def gil_enabled() -> bool:
    """Return True when the GIL is on (always True when Python has no such query)."""
    return bool(getattr(sys, "_is_gil_enabled", lambda: True)())


def main() -> None:
    """Read the state, import the package, read the state again, and print both."""
    before = gil_enabled()
    importlib.import_module("pyrmathquad")
    after = gil_enabled()
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    print(json.dumps({"before": before, "after": after, "free_threaded": free}))


if __name__ == "__main__":
    main()
