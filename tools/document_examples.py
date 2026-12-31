"""Run Python examples on the worked examples page and compare their output."""

import code as code_module
import contextlib
import io
import re
import sys
from pathlib import Path


def main() -> int:
    """Check each Python block against the following text block."""
    page_path = Path("docs/pages/examples.md")
    if not page_path.exists():
        print(
            "docs/pages is not present in unpacked crate; Python worked page check skipped"
        )
        return 0
    page = page_path.read_text(encoding="utf-8")
    pattern = re.compile(r"```python\n(.*?)```\s*```text\n(.*?)```", re.DOTALL)
    examples = pattern.findall(page)
    if len(examples) < 3:
        print("worked page needs at least three Python examples", file=sys.stderr)
        return 1
    sys.path.insert(0, str(Path("python").resolve()))
    for index, (code, expected) in enumerate(examples, 1):
        output = io.StringIO()
        errors = io.StringIO()
        interpreter = code_module.InteractiveInterpreter({"__name__": "__main__"})
        with contextlib.redirect_stdout(output), contextlib.redirect_stderr(errors):
            interpreter.runcode(
                compile(code, f"{page_path}:python example {index}", "exec")
            )
        if errors.getvalue():
            sys.stderr.write(errors.getvalue())
            print(f"worked Python example {index} failed", file=sys.stderr)
            return 1
        if output.getvalue() != expected:
            print(f"worked Python example {index} output differs", file=sys.stderr)
            print(
                f"expected: {expected!r}\nactual:   {output.getvalue()!r}",
                file=sys.stderr,
            )
            return 1
    print(f"worked Python examples: {len(examples)} outputs match")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
