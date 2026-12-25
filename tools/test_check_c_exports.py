#!/usr/bin/env python3
"""Unit tests for the header reader of tools/check_c_exports.py (run with python3 -I)."""

import importlib.util
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
SPEC = importlib.util.spec_from_file_location(
    "check_c_exports", os.path.join(HERE, "check_c_exports.py")
)
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


def names(text):
    return check.header_names(text)


class HeaderReaderTest(unittest.TestCase):
    def test_comment_with_name_is_not_a_declaration(self):
        text = "/* rm_quad_ghost(double x) is only described here */\n"
        self.assertEqual(names(text), set())

    def test_line_comment_with_name_is_not_a_declaration(self):
        text = "// rm_quad_ghost(void);\nint32_t rm_quad_real(void);\n"
        self.assertEqual(names(text), {"rm_quad_real"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = (
            "int32_t rm_quad_apply(double (*rm_quad_cb)(double x, void *ctx),"
            " void *ctx, double *out);\n"
        )
        self.assertEqual(names(text), {"rm_quad_apply"})

    def test_function_pointer_field_is_not_a_declaration(self):
        text = (
            "typedef struct rm_quad_table {\n"
            "    double (*rm_quad_hook)(double x);\n"
            "    int32_t size;\n"
            "} rm_quad_table;\n"
            "int32_t rm_quad_size(const rm_quad_table *t);\n"
        )
        self.assertEqual(names(text), {"rm_quad_size"})

    def test_declaration_on_three_lines(self):
        text = (
            "int32_t\n"
            "rm_quad_three(double a,\n"
            "    double b);\n"
        )
        self.assertEqual(names(text), {"rm_quad_three"})

    def test_macro_is_not_a_declaration(self):
        text = (
            "#define RM_QUAD_ADD(a, b) rm_quad_add((a), (b))\n"
            "#define RM_QUAD_LONG(x) \\\n"
            "    rm_quad_long((x))\n"
            "int32_t rm_quad_real(void);\n"
        )
        self.assertEqual(names(text), {"rm_quad_real"})

    def test_typedef_is_not_a_declaration(self):
        text = "typedef double (*rm_quad_fn)(double x, void *ctx);\n"
        self.assertEqual(names(text), set())

    def test_static_inline_is_not_a_declaration(self):
        text = "static inline int32_t rm_quad_local(void) { return 0; }\n"
        self.assertEqual(names(text), set())

    def test_extern_c_wrapper_and_non_rm_names_are_ignored(self):
        text = (
            'extern "C" {\n'
            "int32_t rm_quad_wrapped(void);\n"
            "int32_t other_name(void);\n"
            "}\n"
        )
        self.assertEqual(names(text), {"rm_quad_wrapped"})


class RemovedDeclarationTest(unittest.TestCase):
    def test_removed_declaration_makes_check_fail(self):
        library = os.path.join(REPO, "target", "release", "libricemath_quad_capi.a")
        header = os.path.join(REPO, "capi", "include", "ricemath_quad.h")
        if not os.path.exists(library):
            self.skipTest("release library not built")
        with open(header, encoding="utf-8") as handle:
            lines = handle.read().split("\n")
        target = next(
            i for i, line in enumerate(lines) if re.match(r"^int32_t rm_quad_trapezoid\(", line)
        )
        # Drop the first line of the declaration; the name then has no declaration.
        del lines[target]
        with tempfile.TemporaryDirectory() as directory:
            copy = os.path.join(directory, "ricemath_quad.h")
            with open(copy, "w", encoding="utf-8") as handle:
                handle.write("\n".join(lines))
            result = subprocess.run(
                [sys.executable, "-I", os.path.join(HERE, "check_c_exports.py"), library, copy],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("exported, not in the header: rm_quad_trapezoid", result.stdout)


if __name__ == "__main__":
    unittest.main()
