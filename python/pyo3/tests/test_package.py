"""Given the compiled package, when inspected, then stubs and metadata agree."""
import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_quad_pyo3 as quad

ROOT = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """Given public names, when signatures are inspected, then stubs cover each name."""
    tree = ast.parse((ROOT / "ricemath_quad_pyo3.pyi").read_text())
    nodes = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    for name in (n for n in dir(quad) if not n.startswith("_")):
        assert name in nodes
        value = getattr(quad, name)
        if inspect.isbuiltin(value):
            assert list(inspect.signature(value).parameters) == [a.arg for a in nodes[name].args.args]
    assert "__version__" in {n.target.id for n in tree.body if isinstance(n, ast.AnnAssign)}


def test_version() -> None:
    """Given Cargo metadata, when imported, then the Python version equals the crate version."""
    assert quad.__version__ == tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
