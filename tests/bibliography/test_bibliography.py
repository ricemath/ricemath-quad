"""Each failure of tools/bibliography.py --check, proved on a small sample tree."""

import contextlib
import importlib.util
import io
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"

WORKS = """[w1]
kind = "paper"
authors = ["A, B."]
title = "T"
year = 2000
checked = "no"
"""
FUNCS = """["foo"]
kind = "algorithm"
method = "docs/methods/m.md#foo"
refs = [ { work = "w1", locator = "p. 1", read = "direct", role = "formula" } ]
"""
METHOD = "# M\n\n## foo\n\nText.\n"
SRC = "/// Doc.\npub fn foo() {}\n"


class Sample:
    """A small repository in a temporary folder."""

    def __init__(self, **over: str) -> None:
        """Write the sample files; `over` replaces files by path."""
        self.dir = Path(tempfile.mkdtemp())
        files = {
            "src/a.rs": SRC,
            "docs/bibliography/works.toml": WORKS,
            "docs/bibliography/functions.toml": FUNCS,
            "docs/bibliography/first-gaps.txt": "",
            "docs/missing-citations.txt": "",
            "docs/methods/m.md": METHOD,
            "spec/foo.yaml": "name: foo\n",
            "README.md": "Copyright (c) 2026 X\n",
        }
        files.update(over)
        for name, text in files.items():
            p = self.dir / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text, encoding="utf-8")

    def run(self, flag: str) -> tuple[int, str]:
        """Run the tool with one flag; return the exit code and stderr."""
        spec = importlib.util.spec_from_file_location("bibliography_tool", TOOL)
        if spec is None or spec.loader is None:
            msg = "cannot load tools/bibliography.py"
            raise RuntimeError(msg)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        old = sys.argv
        sys.argv = [str(TOOL), "--root", str(self.dir), flag]
        err, out = io.StringIO(), io.StringIO()
        try:
            with contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
                code = mod.main()
        finally:
            sys.argv = old
        return code, err.getvalue() + out.getvalue()

    def good(self) -> None:
        """Write the generated files, so that the sample is green."""
        code, err = self.run("--write")
        assert code == 0, err


class Tests(unittest.TestCase):
    """One test for each failure of the check."""

    def tearDown(self) -> None:
        """Remove the sample folders."""
        for d in getattr(self, "samples", []):
            shutil.rmtree(d.dir, ignore_errors=True)

    def sample(self, **over: str) -> Sample:
        """Make a sample and keep it for the clean up."""
        s = Sample(**over)
        self.samples = [*getattr(self, "samples", []), s]
        return s

    def fails(self, s: Sample, text: str) -> None:
        """Assert that the check fails with the text."""
        code, err = s.run("--check")
        assert code == 1, err
        assert text in err

    def test_green_sample(self) -> None:
        """Check: green sample."""
        s = self.sample()
        s.good()
        assert s.run("--check")[0] == 0

    def test_function_without_entry(self) -> None:
        """Check: function without entry."""
        s = self.sample(
            **{"docs/bibliography/functions.toml": "", "src/a.rs": SRC + "pub fn bar() {}\n"}
        )
        self.fails(s, "bar: no entry")

    def test_complete_function_in_gap_list(self) -> None:
        """Check: complete function in gap list."""
        s = self.sample(
            **{
                "docs/missing-citations.txt": "foo\twhy\n",
                "docs/bibliography/first-gaps.txt": "foo\n",
            }
        )
        self.fails(s, "foo: complete, remove it")

    def test_gap_not_in_first_gaps(self) -> None:
        """Check: gap not in first gaps."""
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "foo\twhy\n",
            }
        )
        self.fails(s, "foo: gap name is not in docs/bibliography/first-gaps.txt")

    def test_incomplete_function_in_gap_list_is_green(self) -> None:
        """Check: incomplete function in gap list is green."""
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "foo\twhy\n",
                "docs/bibliography/first-gaps.txt": "foo\n",
            }
        )
        s.good()
        assert s.run("--check")[0] == 0

    def test_incomplete_function_not_in_gap_list(self) -> None:
        """Check: incomplete function not in gap list."""
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(**{"docs/bibliography/functions.toml": funcs})
        self.fails(s, "foo: not complete")

    def test_name_not_in_src(self) -> None:
        """Check: name not in src."""
        s = self.sample(
            **{
                "docs/bibliography/functions.toml": FUNCS
                + '\n["ghost"]\nkind = "same-as"\nof = "foo"\n'
            }
        )
        self.fails(s, "ghost: name does not exist in src/")

    def test_ref_names_no_work(self) -> None:
        """Check: ref names no work."""
        s = self.sample(
            **{"docs/bibliography/functions.toml": FUNCS.replace('work = "w1"', 'work = "nope"')}
        )
        self.fails(s, "ref names no work (nope)")

    def test_via_missing(self) -> None:
        """Check: via missing."""
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        s = self.sample(**{"docs/bibliography/functions.toml": funcs})
        code, out = s.run("--check")[0], s.run("--check")[1:]
        assert code != 0
        assert "read via needs `via`" in "".join(map(str, out))

    def test_heading_missing(self) -> None:
        """Check: heading missing."""
        s = self.sample(**{"docs/methods/m.md": "# M\n"})
        self.fails(s, "foo: method heading is missing")

    def test_locator_missing(self) -> None:
        """Check: locator missing."""
        s = self.sample(
            **{"docs/bibliography/functions.toml": FUNCS.replace('"p. 1"', '"missing"')}
        )
        self.fails(s, "needs a locator")

    def test_written_file_differs(self) -> None:
        """Check: a doc comment that differs from the output of --write fails."""
        s = self.sample()
        s.good()
        src = s.dir / "src/a.rs"
        text = src.read_text(encoding="utf-8").replace("/// # References", "/// # Refs")
        src.write_text(text, encoding="utf-8")
        self.fails(s, "a.rs: differs from the output of --write")

    def test_made_files_are_written_not_compared(self) -> None:
        """Check: works.bib and bibliography.md are written by --check, not compared."""
        s = self.sample()
        s.good()
        bib = s.dir / "docs/bibliography/works.bib"
        good = bib.read_text(encoding="utf-8")
        bib.write_text("changed\n", encoding="utf-8")
        assert s.run("--check")[0] == 0
        assert bib.read_text(encoding="utf-8") == good
        bib.unlink()
        assert s.run("--check")[0] == 0
        assert bib.is_file()

    def test_spec_read_above_register(self) -> None:
        """Check: spec read above register."""
        spec = (
            'name: foo\ncitations:\n  - source: "S"\n    locator: "x"\n'
            "    work: w1\n    read: via\n"
        )
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(
            **{
                "spec/foo.yaml": spec,
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "foo\twhy\n",
                "docs/bibliography/first-gaps.txt": "foo\n",
            }
        )
        self.fails(s, "spec/foo.yaml: read via says more than the register")


if __name__ == "__main__":
    unittest.main()
