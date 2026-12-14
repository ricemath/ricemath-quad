"""Generate MATLAB bindings from the public C declarations."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


def computation(symbol: str, arguments: str, structs: str) -> tuple[str, int]:
    """Adapt pointer/length pairs, callbacks and result structs from the C ABI."""
    narrow = symbol.endswith("_f32")
    setup, call, cleanup, index, vectors = [], [], [], 0, []
    out_type = None
    for argument in arguments.split(","):
        match = re.fullmatch(r"(.*?)\s*(\w+)", argument.strip())
        if match is None:
            message = f"Invalid C argument: {argument!r}"
            raise ValueError(message)
        ctype, name = match.groups()
        ctype = ctype.strip()
        if name == "detail":
            call.append("detail")
        elif name == "ctx":
            call.append("&callback")
        elif name == "out":
            out_type = ctype.removesuffix("*").strip()
            setup.append(f"{out_type} out = {{0}};")
            call.append("&out")
        elif ctype == "size_t":
            call.append(f"mxGetNumberOfElements(args[{vectors[-1]}])")
        else:
            before, expression, after = input_argument(ctype, name, index, vectors, narrow=narrow)
            setup.extend(before)
            call.append(expression)
            cleanup.extend(after)
            index += 1
    if out_type is None:
        message = f"Missing output argument: {symbol}"
        raise ValueError(message)
    setup.append(f"*code = {symbol}({', '.join(call)});")
    setup.extend(cleanup)
    setup.extend(result_code(out_type, structs, narrow=narrow))
    name = symbol.removeprefix("rm_quad_")
    signature = f"static mxArray *call_{name}(const mxArray **args, int32_t *code, "
    return (
        signature + "rm_quad_error_detail *detail) {\n    " + "\n    ".join(setup) + "\n}\n",
        index,
    )


def input_argument(
    ctype: str, name: str, index: int, vectors: list[int], *, narrow: bool
) -> tuple[list[str], str, list[str]]:
    """Adapt one MATLAB input and return its setup, C expression and cleanup."""
    value = f"args[{index}]"
    if name == "f":
        return (
            [
                f'if (!mxIsClass({value}, "function_handle")) invalid("expected callback");',
                f"Callback callback = {{mxDuplicateArray({value}), false}};",
            ],
            "callback_f32" if narrow else "callback_f64",
            ["mxDestroyArray(callback.handle);"],
        )
    if name == "options":
        kind = ctype.removeprefix("const ").removesuffix("*").strip()
        return (
            [f"{kind} options = {{0}};", *option_assignments(value, narrow=narrow)],
            "&options",
            [],
        )
    if "const " in ctype:
        setup = [f"vector({value}, {str(narrow).lower()});"]
        if vectors:
            setup.append(
                f"if (mxGetNumberOfElements({value}) != "
                f'mxGetNumberOfElements(args[{vectors[0]}])) invalid("vector lengths differ");'
            )
        vectors.append(index)
        return setup, f"mxGetData({value})", []
    integer = "true" if ctype == "uint32_t" else "false"
    prefix = "" if ctype == "double" else f"({ctype})"
    return [], f"{prefix}scalar({value}, {integer})", []


def option_assignments(value: str, *, narrow: bool) -> list[str]:
    """Validate and unpack the three C options fields."""
    setup = []
    for field in ("epsabs", "epsrel", "max_evaluations"):
        cast = "uint32_t" if field == "max_evaluations" else ("float" if narrow else "double")
        integer = "true" if field == "max_evaluations" else "false"
        prefix = "" if cast == "double" else f"({cast})"
        setup.append(
            f'options.{field} = {prefix}scalar(option_field({value}, "{field}"), {integer});'
        )
    return setup


def result_code(out_type: str, structs: str, *, narrow: bool) -> list[str]:
    """Serialize the result using its declared C field types."""
    setup, flag = [], "true" if narrow else "false"
    fields = re.search(r"typedef struct " + out_type + r" \{([^}]+)", structs)
    if fields:
        members = {field: kind for kind, field in re.findall(r"(\w+)\s+(\w+);", fields[1])}
        setup.extend(
            (
                "const char *fields[] = {" + ", ".join(f'"{f}"' for f in members) + "};",
                f"mxArray *result = mxCreateStructMatrix(1, 1, {len(members)}, fields);",
            )
        )
        for field, kind in members.items():
            prefix = "" if kind == "double" else "(double)"
            precision = flag if kind in ("float", "double") else "false"
            setup.append(
                f'mxSetField(result, 0, "{field}", number_array({prefix}out.{field}, {precision}));'
            )
        setup.append("return result;")
    else:
        prefix = "(double)" if narrow else ""
        setup.append(f"return number_array({prefix}out, {flag});")
    return setup


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated content, bound names, and deferred declarations."""
    header = (ROOT / "capi/include/ricemath_quad.h").read_text()
    header = re.sub(r"/\*.*?\*/", "", header, flags=re.DOTALL)
    declarations = re.findall(
        r"(int32_t|uint32_t|const char \*)\s*(rm_quad_\w+)\(([^;]*)\);", header
    )
    files = {"miss_hit.cfg": "enable: false\n"}
    adapters, entries, skipped, names = [], [], [], []
    for result, symbol, arguments in declarations:
        name = symbol.removeprefix("rm_quad_")
        if "rm_quad_fn" in arguments or "const " in arguments or "size_t" in arguments:
            body, arity = computation(symbol, arguments, header)
            adapters.append(body)
            entries.append(f'    {{"{name}", {arity}, false, NULL, call_{name}}},')
            names.append(name)
            files[f"+ricemath/+quad/{name}.m"] = (
                f"function varargout = {name}(varargin)\n"
                f"% {name.upper()} Call the C ABI; omit pointer lengths and output arguments.\n"
                f"% Usage: [result, err] = ricemath.quad.{name}(...);\n"
                "% Inputs follow C argument order; vectors must match the named precision.\n"
                "% Output: C result struct or scalar; err contains full C code and detail.\n"
                "% One output throws C errors; callback errors always rethrow unchanged.\n"
                f"% {COPYRIGHT}\n"
                f"    [varargout{{1:nargout}}] = ricemath_quad_call('{name}', varargin{{:}});\n"
                "end\n"
            )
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
        entries.append(f'    {{"{name}", {arity}, {signed}, call_{name}, NULL}},')
        files[f"+ricemath/+quad/{name}.m"] = (
            f"function result = {name}(varargin)\n"
            f"% {name.upper()} Call the C library {name} function.\n"
            f"% Usage: result = ricemath.quad.{name}({'value' if arity else ''});\n"
            "% Inputs: real numeric values (dimensionless); scalar or arrays.\n"
            "% Outputs: C result, with C struct field names and input shape.\n"
            "% Errors: ricemath:quad:<C kind name> with C error detail text.\n"
            f"% {COPYRIGHT}\n"
            f"    result = ricemath_quad_call('{name}', varargin{{:}});\nend\n"
        )
    files["ricemath_quad_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(adapters)
        + "static const Entry entries[] = {\n"
        + "\n".join(entries)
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
        output = skipped if args.list_skipped else names
        if output:
            print("\n".join(output))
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
