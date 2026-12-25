"""Unit tests for the header reader of tools/check_c_exports.py (run with python3 -I)."""

import importlib.util
import re
import subprocess
import sys
import tempfile
import unittest
from importlib.machinery import ModuleSpec
from pathlib import Path
from types import ModuleType

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
SPEC = importlib.util.spec_from_file_location("check_c_exports", HERE / "check_c_exports.py")
if SPEC is None or SPEC.loader is None:
    sys.exit("cannot load tools/check_c_exports.py")
check: ModuleType = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


def names(text: str) -> set[str]:
    """Return the header names of a header text."""
    return check.header_names(text)


class HeaderReaderTest(unittest.TestCase):
    """The header reader takes only file-level rm_ declarations."""

    def test_comment_with_name_is_not_a_declaration(self) -> None:
        """A block comment naming a function declares nothing."""
        text = "/* rm_quad_ghost(double x) is only described here */\n"
        self.assertEqual(names(text), set())

    def test_line_comment_with_name_is_not_a_declaration(self) -> None:
        """A line comment naming a function declares nothing."""
        text = "// rm_quad_ghost(void);\nint32_t rm_quad_real(void);\n"
        self.assertEqual(names(text), {"rm_quad_real"})

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """A callback parameter named rm_ is not a declaration."""
        text = (
            "int32_t rm_quad_apply(double (*rm_quad_cb)(double x, void *ctx),"
            " void *ctx, double *out);\n"
        )
        self.assertEqual(names(text), {"rm_quad_apply"})

    def test_function_pointer_field_is_not_a_declaration(self) -> None:
        """A function pointer field inside a struct is not a declaration."""
        text = (
            "typedef struct rm_quad_table {\n"
            "    double (*rm_quad_hook)(double x);\n"
            "    int32_t size;\n"
            "} rm_quad_table;\n"
            "int32_t rm_quad_size(const rm_quad_table *t);\n"
        )
        self.assertEqual(names(text), {"rm_quad_size"})

    def test_declaration_on_three_lines(self) -> None:
        """A declaration spread over three lines is one declaration."""
        text = "int32_t\nrm_quad_three(double a,\n    double b);\n"
        self.assertEqual(names(text), {"rm_quad_three"})

    def test_macro_is_not_a_declaration(self) -> None:
        """Macros, including continued macros, are not declarations."""
        text = (
            "#define RM_QUAD_ADD(a, b) rm_quad_add((a), (b))\n"
            "#define RM_QUAD_LONG(x) \\\n"
            "    rm_quad_long((x))\n"
            "int32_t rm_quad_real(void);\n"
        )
        self.assertEqual(names(text), {"rm_quad_real"})

    def test_typedef_is_not_a_declaration(self) -> None:
        """A typedef of a function pointer type is not a declaration."""
        text = "typedef double (*rm_quad_fn)(double x, void *ctx);\n"
        self.assertEqual(names(text), set())

    def test_static_inline_is_not_a_declaration(self) -> None:
        """A static inline function with a body is not a declaration."""
        text = "static inline int32_t rm_quad_local(void) { return 0; }\n"
        self.assertEqual(names(text), set())

    def test_extern_c_wrapper_and_non_rm_names_are_ignored(self) -> None:
        """The extern C wrapper is skipped and names without rm_ are ignored."""
        text = 'extern "C" {\nint32_t rm_quad_wrapped(void);\nint32_t other_name(void);\n}\n'
        self.assertEqual(names(text), {"rm_quad_wrapped"})


class RemovedDeclarationTest(unittest.TestCase):
    """A copy of the real header with one declaration removed must fail the check."""

    def test_removed_declaration_makes_check_fail(self) -> None:
        """Removing rm_quad_trapezoid from a copy makes the check exit 1."""
        library = REPO / "target" / "release" / "libricemath_quad_capi.a"
        header = REPO / "capi" / "include" / "ricemath_quad.h"
        if not library.exists():
            self.skipTest("release library not built")
        lines = header.read_text(encoding="utf-8").split("\n")
        target = next(
            i for i, line in enumerate(lines) if re.match(r"^int32_t rm_quad_trapezoid\(", line)
        )
        # Drop the first line of the declaration; the name then has no declaration.
        del lines[target]
        with tempfile.TemporaryDirectory() as directory:
            copy = Path(directory) / "ricemath_quad.h"
            copy.write_text("\n".join(lines), encoding="utf-8")
            result = subprocess.run(
                [
                    sys.executable,
                    "-I",
                    str(HERE / "check_c_exports.py"),
                    str(library),
                    str(copy),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("exported, not in the header: rm_quad_trapezoid", result.stdout)


if __name__ == "__main__":
    unittest.main()
