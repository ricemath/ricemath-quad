"""Generate MATLAB bindings from the public C declarations."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NOT_OFFERED: set[str] = set()
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


def wrapper(name: str, arity: int) -> str:
    """Return the text of one namespace wrapper."""
    inputs = "value" if arity == 1 else ", ".join(f"arg{k + 1}" for k in range(arity))
    return (
        f"function [result, err] = {name}(varargin)\n"
        f"% {name.upper()} Call the C library {name} function.\n"
        f"% Usage: result = ricemath.quad.{name}({inputs});\n"
        "% Inputs: real double values or vectors, options structs, function handles.\n"
        "% Outputs: C result, with C struct field names and input shape.\n"
        "% Errors: ricemath:quad:<C kind name>; [result, err] returns err instead.\n"
        f"% {COPYRIGHT}\n"
        "    if nargout > 1\n"
        f"        [result, err] = ricemath_quad_call('{name}', varargin{{:}});\n"
        "    else\n"
        f"        result = ricemath_quad_call('{name}', varargin{{:}});\n"
        "    end\nend\n"
    )


# C type -> (setup line or "", call expression, consumes a user argument).
ARGUMENTS = {
    "rm_quad_fn": ("cb.handle = callback_arg({item});", "trampoline", True),
    "rm_quad_fn_n": ("cb.handle = callback_arg({item});", "trampoline_n", True),
    "double": ("", "real_arg({item})", True),
    "uint32_t": ("", "u32_arg({item})", True),
    "const rm_quad_options *": ("rm_quad_options opt = options_arg({item});", "&opt", True),
    "const double *": ("const Slice s{slice} = slice_arg({item});", "s{slice}.data", True),
    "size_t": ("", "s0.length", False),
    "size_t#": ("", "size_arg({item})", True),
    "void *": ("", "&cb", False),
    "rm_quad_error_detail *": ("", "&detail", False),
}


def wide_adapter(name: str, symbol: str, arguments: str) -> tuple[str, int]:
    """Return a C adapter for slice, options and callback arguments, and its arity."""
    lines = [
        "Callback cb = {NULL};",
        "rm_quad_error_detail detail;",
        "(void)memset(&detail, 0, sizeof(detail));",
    ]
    call, slices, user, kind, names, sizes, vector = [], 0, 0, "double", [], 0, False
    for parameter in arguments.replace("\n", " ").split(","):
        found = re.match(r"\s*(.+?)\s*(\w+)$", parameter)
        ctype = found.group(1) if found else ""
        pname = found.group(2) if found else ""
        if ctype == "size_t":
            sizes += 1
            ctype = "size_t" if sizes == 1 else "size_t#"
        setup, expression, consumes = ARGUMENTS.get(ctype, ("", "&out", False))
        if pname in ("buf", "work") and ctype == "double *":
            # Output vector (buf) or hidden scratch (work), one value per sample.
            qualifier = "" if pname == "buf" else "const "
            setup = f"{qualifier}mxArray *{pname}_array = vector_array(s0.length);"
            expression, consumes = f"mxGetPr({pname}_array)", False
            vector = vector or pname == "buf"
        elif ctype not in ARGUMENTS:
            kind = ctype.removesuffix(" *")
        if ctype == "size_t":
            lines.extend(
                f"square_length(s0, s{k});" if names[k] == "cov" else f"same_length(s0, s{k});"
                for k in range(1, slices)
            )
        values = {"item": f"a[{user}]", "slice": slices}
        lines.extend([setup.format(**values)] if setup else [])
        call.append(expression.format(**values))
        if ctype == "const double *":
            names.append(pname)
            slices += 1
        user += consumes
    if vector:
        pass
    elif kind == "double":
        lines.append("double out = 0.0;")
    else:
        lines.extend([f"{kind} out;", "(void)memset(&out, 0, sizeof(out));"])
    lines.extend(
        (
            f"const int32_t code = {symbol}({', '.join(call)});",
            "release_callback(&cb);",
            "check_detail(code, &detail);",
            "return buf_array;"
            if vector
            else "return number_array(out, false);"
            if kind == "double"
            else f"return out_{kind}(&out);",
        )
    )
    body = "\n".join("    " + line for line in lines)
    return f"static mxArray *call_{name}(const mxArray *const *a)\n{{\n{body}\n}}\n", user


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated content, bound names, and deferred declarations."""
    header = (ROOT / "capi/include/ricemath_quad.h").read_text()
    header = re.sub(r"/\*.*?\*/", "", header, flags=re.DOTALL)
    declarations = re.findall(
        r"(int32_t|uint32_t|const char \*)\s*(rm_quad_\w+)\(([^;]*)\);", header
    )
    files = {"miss_hit.cfg": "enable: false\n"}
    adapters, entries, wide, skipped, names = [], [], [], [], []
    for result, symbol, arguments in declarations:
        name = symbol.removeprefix("rm_quad_")
        if name.removesuffix("_f32") in NOT_OFFERED:
            continue
        if "rm_quad_fn" in arguments or "const " in arguments or "size_t" in arguments:
            if not name.endswith("_f32"):
                source, arity = wide_adapter(name, symbol, arguments)
                adapters.append(source)
                wide.append(f'    {{"{name}", {arity}, call_{name}}},')
                names.append(name)
                files[f"+ricemath/+quad/{name}.m"] = wrapper(name, arity)
            continue
        names.append(name)
        defaults = name.startswith("options_default")
        arity = int(arguments.strip() != "void" and not defaults)
        if defaults:
            suffix = "_f32" if name.endswith("_f32") else ""
            body = f"rm_quad_options{suffix} out; check_code({symbol}(&out));"
            body += " return options_array(out.epsabs, out.epsrel, out.max_evaluations, "
            body += "true);" if suffix else "false);"
        else:
            argument = (
                "(int32_t)value"
                if "int32_t" in arguments and "uint32_t" not in arguments
                else "(uint32_t)value"
            )
            call = f"{symbol}({argument if arity else ''})"
            body = (
                f"return mxCreateString({call});"
                if result == "const char *"
                else f"return number_array((double){call}, narrow);"
            )
        adapters.append(
            f"static mxArray *call_{name}(double value, bool narrow) {{\n"
            f"    (void)value; (void)narrow; {body}\n}}\n"
        )
        signed = "true" if "int32_t" in arguments and "uint32_t" not in arguments else "false"
        entries.append(f'    {{"{name}", {arity}, {signed}, call_{name}}},')
        files[f"+ricemath/+quad/{name}.m"] = wrapper(name, arity)
    files["ricemath_quad_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(adapters)
        + "static const Entry entries[] = {\n"
        + "\n".join(entries)
        + "\n};\n"
        + "static const Wide wide_entries[] = {\n"
        + "\n".join(wide)
        + "\n};\n"
    )
    return files, names, skipped


def main() -> None:
    """Write outputs, verify them with diffs, or report the binding inventory."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    args = parser.parse_args()
    files, names, skipped = generate()
    if args.list or args.list_skipped:
        print("\n".join(skipped if args.list_skipped else names))
        return
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = False
    for name in sorted(files.keys() | stale):
        path = DEST / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "")
        if old != new or name in stale:
            if args.check:
                diff = "".join(
                    difflib.unified_diff(
                        old.splitlines(keepends=True),
                        new.splitlines(keepends=True),
                        fromfile=str(path),
                        tofile="generated/" + name,
                    )
                )
                print(diff or f"--- {path}\n+++ generated/{name}\n@@ stale file @@")
                failed = True
            elif name in stale:
                path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(new)
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
