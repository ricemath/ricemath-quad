"""Each failure of tools/bibliography.py --check, proved on a small sample tree (standard library)."""

import shutil
import subprocess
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

    def __init__(self, **over):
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

    def run(self, flag):
        r = subprocess.run([sys.executable, "-I", str(TOOL), "--root", str(self.dir), flag], capture_output=True, text=True, check=False)
        return r.returncode, r.stderr

    def good(self):
        """Write the generated files, so that the sample is green."""
        code, err = self.run("--write")
        assert code == 0, err


class Tests(unittest.TestCase):
    def tearDown(self):
        for d in getattr(self, "samples", []):
            shutil.rmtree(d.dir, ignore_errors=True)

    def sample(self, **over):
        s = Sample(**over)
        self.samples = getattr(self, "samples", []) + [s]
        return s

    def fails(self, s, text):
        code, err = s.run("--check")
        self.assertEqual(code, 1, err)
        self.assertIn(text, err)

    def test_green_sample(self):
        s = self.sample()
        s.good()
        self.assertEqual(s.run("--check")[0], 0)

    def test_function_without_entry(self):
        s = self.sample(**{"docs/bibliography/functions.toml": "", "src/a.rs": SRC + "pub fn bar() {}\n"})
        self.fails(s, "bar: no entry")

    def test_complete_function_in_gap_list(self):
        s = self.sample(**{"docs/missing-citations.txt": "foo\twhy\n", "docs/bibliography/first-gaps.txt": "foo\n"})
        self.fails(s, "foo: complete, remove it")

    def test_gap_not_in_first_gaps(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(**{"docs/bibliography/functions.toml": funcs, "docs/missing-citations.txt": "foo\twhy\n"})
        self.fails(s, "foo: gap name is not in docs/bibliography/first-gaps.txt")

    def test_incomplete_function_in_gap_list_is_green(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(**{"docs/bibliography/functions.toml": funcs, "docs/missing-citations.txt": "foo\twhy\n", "docs/bibliography/first-gaps.txt": "foo\n"})
        s.good()
        self.assertEqual(s.run("--check")[0], 0)

    def test_incomplete_function_not_in_gap_list(self):
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(**{"docs/bibliography/functions.toml": funcs})
        self.fails(s, "foo: not complete")

    def test_name_not_in_src(self):
        s = self.sample(**{"docs/bibliography/functions.toml": FUNCS + '\n["ghost"]\nkind = "same-as"\nof = "foo"\n'})
        self.fails(s, "ghost: name does not exist in src/")

    def test_ref_names_no_work(self):
        s = self.sample(**{"docs/bibliography/functions.toml": FUNCS.replace('work = "w1"', 'work = "nope"')})
        self.fails(s, "ref names no work (nope)")

    def test_via_missing(self):
        s = self.sample(**{"docs/bibliography/functions.toml": FUNCS.replace('read = "direct"', 'read = "via"')})
        self.fails(s, "read via needs `via`")

    def test_heading_missing(self):
        s = self.sample(**{"docs/methods/m.md": "# M\n"})
        self.fails(s, "foo: method heading is missing")

    def test_locator_missing(self):
        s = self.sample(**{"docs/bibliography/functions.toml": FUNCS.replace('"p. 1"', '"missing"')})
        self.fails(s, "needs a locator")

    def test_written_file_differs(self):
        s = self.sample()
        s.good()
        (s.dir / "docs/bibliography/works.bib").write_text("changed\n", encoding="utf-8")
        self.fails(s, "works.bib: differs from the output of --write")

    def test_spec_read_above_register(self):
        spec = 'name: foo\ncitations:\n  - source: "S"\n    locator: "x"\n    work: w1\n    read: via\n'
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
        s = self.sample(**{"spec/foo.yaml": spec, "docs/bibliography/functions.toml": funcs, "docs/missing-citations.txt": "foo\twhy\n", "docs/bibliography/first-gaps.txt": "foo\n"})
        self.fails(s, "spec/foo.yaml: read via says more than the register")


if __name__ == "__main__":
    unittest.main()
