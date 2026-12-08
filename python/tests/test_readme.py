#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given python/README.md, when checked, then its example, links and text are right for PyPI."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path
from unittest import TestCase

expect = TestCase().assertTrue
PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)


def test_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the first python block, when run, then it prints the block that follows it."""
    blocks = FENCE.findall(README)
    kinds = [kind for kind, _ in blocks]
    first = kinds.index("python")
    expect(kinds[first + 1] == "text")
    code, expected = blocks[first][1], blocks[first + 1][1]
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    expect(out.getvalue() == expected)


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme file, a short description, URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    expect('readme = "README.md"' in text)
    project = tomllib.loads(text)["project"]
    expect(isinstance(project["readme"], str))
    expect(len(project["description"]) <= MAX_DESCRIPTION)
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        expect(project["urls"][key].startswith("https://"))


def test_every_link_is_absolute() -> None:
    """Given the readme, when its links are read, then every target starts with https."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    expect(bool(targets))
    expect(all(target.startswith("https://") for target in targets))


def test_first_line_and_sections() -> None:
    """Given the readme, when read, then the title, the sections and the install command match."""
    expect(README.splitlines()[0] == "# pyrmathquad")
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    expect(
        headings
        == [
            "Install",
            "Example",
            "What you can calculate",
            "Errors and number types",
            "Accuracy",
            "Rust core",
            "Licence",
        ],
    )
    expect("pip install pyrmathquad" in README)


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        expect(banned not in README)
