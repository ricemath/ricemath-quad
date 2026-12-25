#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given python/README.md, when checked, then its example, links and text are right for PyPI."""

import ast
import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path
from unittest import TestCase

import pyrmathquad as quad
import pytest

expect = TestCase().assertTrue
PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")


def public_functions() -> list[ast.FunctionDef]:
    """Read both public API inventories, keeping the common Python signatures."""
    functions = {}
    for filename in ("__init__.pyi", "_native_pyo3.pyi"):
        stub = ast.parse((PYTHON_DIR / "pyrmathquad" / filename).read_text())
        for node in stub.body:
            if isinstance(node, ast.FunctionDef):
                functions.setdefault(node.name, node)
    return list(functions.values())


FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


@pytest.mark.parametrize(
    ("code", "expected"),
    [
        (code, blocks[index + 1][1] if index + 1 < len(blocks) else "")
        for blocks in [FENCE.findall(README)]
        for index, (kind, code) in enumerate(blocks)
        if kind == "python"
    ],
)
def test_example_runs_and_prints_the_documented_output(
    code: str,
    expected: str,
    tmp_path: Path,
) -> None:
    """Given each Python block, when run alone, then its output matches the next block."""
    # The source-only fallback has no batch API; run these examples with the wheel too.
    batch_calls = {
        "gauss_legendre_batch",
        "trapezoid_batch",
        "simpson_batch",
        "batch_kernel",
    }
    if any(f"quad.{name}(" in code and not hasattr(quad, name) for name in batch_calls):
        pytest.skip("batch examples require the installed wheel")
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue() == expected


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme file, a short description, URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    expect('readme = "README.md"' in text)
    project = tomllib.loads(text)["project"]
    expect(isinstance(project["readme"], str))
    expect(len(project["description"]) <= MAX_DESCRIPTION)
    base = "https://github.com/ricemath/ricemath-quad"
    for key, suffix in {
        "Homepage": "",
        "Documentation": "/blob/main/docs/python.md",
        "Repository": "",
        "Issues": "/issues",
        "Changelog": "/blob/main/CHANGELOG.md",
    }.items():
        assert project["urls"][key] == base + suffix
    assert project["keywords"]
    assert "Intended Audience :: Science/Research" in project["classifiers"]
    assert "Topic :: Scientific/Engineering :: Mathematics" in project["classifiers"]
    assert not any(item.startswith("License ::") for item in project["classifiers"])


def test_every_link_is_absolute() -> None:
    """Given page links, when read, then targets are absolute or name a section."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    expect(bool(targets))
    expect(all(target.startswith(("https://", "#")) for target in targets))
    anchors = {
        heading.lower().replace(" ", "-")
        for heading in re.findall(r"^#{1,6} (.*)$", README, re.MULTILINE)
    }
    for target in targets:
        if target.startswith("#"):
            assert target[1:] in anchors, target


def test_first_line_and_sections() -> None:
    """Given the readme, when read, then the title, the sections and the install command match."""
    expect(README.splitlines()[0] == "# pyrmathquad")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    expect(
        headings
        == [
            "Install",
            "Quick start",
            "Functions",
            "Errors",
            "Number types",
            "Accuracy",
            "Release notes",
            "Help",
        ],
    )
    expect("pip install pyrmathquad" in README)


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        expect(banned not in README)


def test_every_function_has_a_complete_section() -> None:
    """Given the stubs, when read, then every function has a complete documented family."""
    sections = dict(
        re.findall(
            r"^### (\w+)\n(.*?)(?=^### |^## |\Z)", README, re.MULTILINE | re.DOTALL
        )
    )
    for node in public_functions():
        if not isinstance(node, ast.FunctionDef):
            continue
        name = node.name.removesuffix("_f32")
        assert name in sections, node.name
        body = sections[name]
        assert node.name in body
        assert f"](#{name.replace('_', '-')})" in README or f"](#{name})" in README
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            assert f"**{label}:**" in body, (name, label)
        assert "| Name | Type | Unit | Meaning | Limits |" in body


def test_each_python_example_has_an_output_block() -> None:
    """Given the examples, when parsed, then each Python block has a text output block."""
    blocks = FENCE.findall(README)
    for index, (kind, _) in enumerate(blocks):
        if kind == "python":
            assert index + 1 < len(blocks)
            assert blocks[index + 1][0] == "text"


def test_shared_plain_words_and_footer() -> None:
    """Given the page, when checked, then its shared text matches and the footer ends it."""
    root = PYTHON_DIR.parent
    page_check = runpy.run_path(str(root / "tools" / "check_pages.py"))
    reference = page_check["sections"](
        (root / "docs" / "pages" / "functions.md").read_text()
    )
    sections = page_check["sections"](README)
    for name in sections:
        if name in reference and name != "functions":
            expected = page_check["plain"](reference[name])
            if expected is not None:
                assert page_check["plain"](sections[name]) == expected, name
    assert README.splitlines()[2] == page_check["LANGUAGES"]
    assert README.rstrip().endswith(page_check["FOOTER"])
    for banned in page_check["BANNED"]:
        assert banned not in README
    assert "2026-12-10" in sections["releasenotes"]
    assert "0.1.1" in sections["releasenotes"]
    assert "0.1.2 — 2026-12-14" in sections["releasenotes"]


def test_call_signatures_match_the_type_stubs() -> None:
    """Given the type stubs, when calls are compared, then names and type hints agree."""
    calls = re.findall(r"\*\*Call:\*\*\n\n```text\n(.*?)```", README, re.DOTALL)
    documented = {
        node.name: node
        for call in calls
        for node in ast.parse(
            "\n".join("def " + line + ": ..." for line in call.splitlines())
        ).body
        if isinstance(node, ast.FunctionDef)
    }
    aliases = {
        "_F": "Callable[[float], float]",
        "_T": "float",
        "_O": "Options | None",
        "_I": "Integral",
        "_P": "Pair",
        "_B": "object",
        "_C": "Callable[[int, list[float]], Sequence[float]]",
    }
    for node in public_functions():
        if not isinstance(node, ast.FunctionDef):
            continue
        call = documented[node.name]
        assert [arg.arg for arg in call.args.args] == [
            arg.arg for arg in node.args.args
        ]
        for actual, expected in zip(
            [arg.annotation for arg in call.args.args] + [call.returns],
            [arg.annotation for arg in node.args.args] + [node.returns],
            strict=True,
        ):
            assert actual is not None
            assert expected is not None
            annotation = ast.unparse(expected)
            assert ast.unparse(actual) == aliases.get(annotation, annotation)
        assert len(call.args.defaults) == len(node.args.defaults)
        for actual, expected in zip(
            call.args.defaults, node.args.defaults, strict=True
        ):
            if isinstance(expected, ast.Constant) and expected.value is Ellipsis:
                continue
            assert ast.dump(actual) == ast.dump(expected)
