"""Run Python examples on the worked examples page and compare their output."""

import re
import subprocess
import sys
from pathlib import Path


def main() -> int:
    """Check each Python block against the following text block."""
    page_path = Path("docs/pages/examples.md")
    if not page_path.exists():
        print("docs/pages is not present in unpacked crate; Python worked page check skipped")
        return 0
    page = page_path.read_text(encoding="utf-8")
    pattern = re.compile(r"```python\n(.*?)```\s*```text\n(.*?)```", re.DOTALL)
    examples = pattern.findall(page)
    if len(examples) < 3:
        print("worked page needs at least three Python examples", file=sys.stderr)
        return 1
    package = str(Path("python").resolve())
    for index, (code, expected) in enumerate(examples, 1):
        result = subprocess.run(
            [sys.executable, "-c", f"import sys; sys.path.insert(0, {package!r})\n{code}"],
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode != 0:
            sys.stderr.write(result.stderr)
            print(f"worked Python example {index} exited {result.returncode}", file=sys.stderr)
            return 1
        if result.stdout != expected:
            print(f"worked Python example {index} output differs", file=sys.stderr)
            print(f"expected: {expected!r}\nactual:   {result.stdout!r}", file=sys.stderr)
            return 1
    print(f"worked Python examples: {len(examples)} outputs match")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
