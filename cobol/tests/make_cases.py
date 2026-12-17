"""Write the COBOL test data from the repository fixtures. Standard library only.

Usage: python3 -I make_cases.py FIXTURE_DIR OUTPUT_FILE
Lines of the output: S (sampled rule), numbers as decimal text.
"""

import sys
from collections.abc import Iterator
from pathlib import Path

PER_RULE = 6
MAX_N = 17


def rows(path: Path) -> Iterator[dict[str, str]]:
    """Yield dicts of the tab separated file, skipping the comment lines."""
    head = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line:
            continue
        cells = line.split("\t")
        if head is None:
            head = cells
        else:
            yield dict(zip(head, cells, strict=True))


def samples(fixtures: Path) -> Iterator[str]:
    """Lines for the sampled rules with few points."""
    taken = {}
    for r in rows(fixtures / "samples.tsv"):
        n = int(r["n"])
        if n > MAX_N or taken.get(r["rule"], 0) >= PER_RULE:
            continue
        taken[r["rule"]] = taken.get(r["rule"], 0) + 1
        xs = r["xs"].split(",") if r["xs"] != "-" else ["0"] * n
        ys = r["ys"].split(",")
        fields = [r["rule"], str(n), r["dx"], r["o"], r["tol"], *xs, *ys]
        yield "S " + " ".join(fields)


def main() -> None:
    """Write the output file."""
    fixtures = Path(sys.argv[1])
    out = list(samples(fixtures))
    Path(sys.argv[2]).write_text("\n".join(out) + "\nE\n", encoding="utf-8")


if __name__ == "__main__":
    main()
