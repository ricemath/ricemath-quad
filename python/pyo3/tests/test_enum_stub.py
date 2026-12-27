# Copyright (c) 2026 Kevin J. Rice
"""The type stub of the compiled layer agrees with the built package (read with ast)."""

import ast
import importlib
from pathlib import Path

import pytest

STUB = Path(__file__).resolve().parents[2] / "pyrmathquad" / "_native_pyo3.pyi"


def _problems(stub_source: str, package) -> list[str]:
    """Each way the stub and the package disagree; an empty list means they agree."""
    tree = ast.parse(stub_source)
    found: list[str] = []
    for node in tree.body:
        if isinstance(node, ast.ClassDef):
            if not hasattr(package, node.name):
                found.append(f"missing name: {node.name}")
                continue
            cls = getattr(package, node.name)
            bases = [ast.unparse(base) for base in node.bases]
            for item in node.body:
                names: list[str] = []
                if isinstance(item, ast.FunctionDef | ast.AsyncFunctionDef):
                    names = [item.name]
                elif isinstance(item, ast.AnnAssign) and isinstance(
                    item.target, ast.Name
                ):
                    names = [item.target.id]
                elif isinstance(item, ast.Assign):
                    names = [t.id for t in item.targets if isinstance(t, ast.Name)]
                for name in names:
                    if name.startswith("__") and name.endswith("__"):
                        continue
                    # Exception attributes are set per instance; only methods are class attributes.
                    is_exception = isinstance(cls, type) and issubclass(
                        cls, BaseException
                    )
                    if is_exception and not isinstance(item, ast.FunctionDef):
                        continue
                    if not hasattr(cls, name):
                        found.append(f"missing field: {node.name}.{name}")
                if bases == ["IntEnum"]:
                    for name in names:
                        if not isinstance(getattr(cls, name, None), int):
                            found.append(f"member not int: {node.name}.{name}")
        elif isinstance(node, ast.FunctionDef) and not hasattr(package, node.name):
            found.append(f"missing name: {node.name}")
    return found


@pytest.fixture(scope="module")
def package():
    return importlib.import_module("pyrmathquad._native_pyo3")


def test_stub_matches_built_package(package) -> None:
    assert _problems(STUB.read_text(encoding="utf-8"), package) == []


def test_stub_check_finds_a_missing_name(package, tmp_path: Path) -> None:
    changed = (
        STUB.read_text(encoding="utf-8") + "\ndef no_such_function() -> None: ...\n"
    )
    assert "missing name: no_such_function" in _problems(changed, package)


def test_stub_check_finds_a_missing_field(package) -> None:
    changed = STUB.read_text(encoding="utf-8").replace(
        "class Integral:", "class Integral:\n    no_such_field: float", 1
    )
    assert "missing field: Integral.no_such_field" in _problems(changed, package)


def test_stub_check_finds_a_member_that_is_not_an_int(package) -> None:
    changed = STUB.read_text(encoding="utf-8").replace(
        "class Pair(IntEnum):", "class Pair(IntEnum):\n    BAD = 'x'", 1
    )
    assert "member not int: Pair.BAD" in _problems(changed, package)
