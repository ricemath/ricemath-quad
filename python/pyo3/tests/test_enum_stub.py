# Copyright (c) 2026 Kevin J. Rice
"""The type stub of the compiled layer agrees with the built package (read with ast)."""

import ast
import importlib
from functools import reduce
from pathlib import Path
from types import ModuleType

import pytest

STUB = Path(__file__).resolve().parents[2] / "pyrmathquad" / "_native_pyo3.pyi"


def _names(item: ast.stmt) -> list[str]:
    """Return names declared by a stub class body item."""
    if isinstance(item, ast.FunctionDef | ast.AsyncFunctionDef):
        return [item.name]
    if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name):
        return [item.target.id]
    if isinstance(item, ast.Assign):
        return [t.id for t in item.targets if isinstance(t, ast.Name)]
    return []


def _is_dunder(name: str) -> bool:
    return name.startswith("__") and name.endswith("__")


def _field_problems(node: ast.ClassDef, cls: type, item: ast.stmt) -> list[str]:
    """Each declared name of one class body item that the class lacks."""
    # Exception attributes are set per instance; only methods are class attributes.
    is_exception = issubclass(cls, BaseException)
    found: list[str] = []
    for name in _names(item):
        if _is_dunder(name):
            continue
        if is_exception and not isinstance(item, ast.FunctionDef):
            continue
        if not hasattr(cls, name):
            found.append(f"missing field: {node.name}.{name}")
    return found


def _member_problems(node: ast.ClassDef, cls: type) -> list[str]:
    """Each IntEnum member of the class that is not an int."""
    if [ast.unparse(base) for base in node.bases] != ["IntEnum"]:
        return []
    found: list[str] = []
    members = [name for item in node.body for name in _names(item) if not _is_dunder(name)]
    found.extend(
        [
            f"member not int: {node.name}.{name}"
            for name in members
            if not isinstance(getattr(cls, name, None), int)
        ]
    )
    return found


def _class_problems(node: ast.ClassDef, cls: type) -> list[str]:
    found = _member_problems(node, cls)
    for item in node.body:
        found.extend(_field_problems(node, cls, item))
    return found


def _problems(stub_source: str, package: ModuleType) -> list[str]:
    """Each way the stub and the package disagree; an empty list means they agree."""
    found: list[str] = []
    for node in ast.parse(stub_source).body:
        if isinstance(node, ast.ClassDef):
            if hasattr(package, node.name):
                found.extend(_class_problems(node, getattr(package, node.name)))
            else:
                found.append(f"missing name: {node.name}")
        elif isinstance(node, ast.FunctionDef) and not hasattr(package, node.name):
            found.append(f"missing name: {node.name}")
    return found


@pytest.fixture(scope="module")
def package() -> ModuleType:
    """Load compiled package module."""
    return importlib.import_module("pyrmathquad._native_pyo3")


def test_stub_matches_built_package(package: ModuleType) -> None:
    """Check the stub against the built package."""
    assert not _problems(STUB.read_text(encoding="utf-8"), package)


def test_stub_check_finds_a_missing_name(package: ModuleType) -> None:
    """Detect a missing public name."""
    changed = STUB.read_text(encoding="utf-8") + "\ndef no_such_function() -> None: ...\n"
    assert "missing name: no_such_function" in _problems(changed, package)


def test_stub_check_finds_missing_field_and_noninteger_member(package: ModuleType) -> None:
    """Detect both missing class fields and noninteger enum members."""
    source = STUB.read_text(encoding="utf-8")
    replacements = [
        ("class Integral:", "class Integral:\n    no_such_field: float"),
        ("class Pair(IntEnum):", "class Pair(IntEnum):\n    BAD = 'x'"),
    ]
    changed = reduce(lambda text, pair: text.replace(pair[0], pair[1], 1), replacements, source)
    problems = _problems(changed, package)
    assert "missing field: Integral.no_such_field" in problems
    assert "member not int: Pair.BAD" in problems
