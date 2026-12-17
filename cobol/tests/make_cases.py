"""Write the COBOL test data from the repository fixtures. Standard library only.

Usage: python3 -I make_cases.py FIXTURE_DIR OUTPUT_FILE
Lines of the output: P (problem) or S (sampled rule), numbers as decimal text.
"""

import sys
from collections.abc import Iterator
from pathlib import Path

FAMILIES = {"power": 1, "exp": 2, "runge": 3, "cos": 4, "xsin": 5, "lorentz": 6, "gpeak": 7}
PER_FAMILY = 2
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


def problems(fixtures: Path) -> Iterator[str]:
    """Lines for finite, smooth problems of the families a COBOL callback computes."""
    taken = {}
    for r in rows(fixtures / "problems.tsv"):
        fam = r["family"]
        if fam not in FAMILIES or r["hard"] != "0" or r["ends_finite"] != "1":
            continue
        params = [float(p) for p in r["params"].split(",") if p]
        if fam == "power" and params[0] <= 0.0:
            continue
        if taken.get(fam, 0) >= PER_FAMILY or "inf" in r["a"] + r["b"]:
            continue
        taken[fam] = taken.get(fam, 0) + 1
        params += [0.0] * (2 - len(params))
        fields = [
            r["id"],
            str(FAMILIES[fam]),
            repr(params[0]),
            repr(params[1]),
            r["a"],
            r["b"],
            r["o"],
        ]
        yield "P " + " ".join(fields)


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
    out = list(problems(fixtures)) + list(samples(fixtures))
    Path(sys.argv[2]).write_text("\n".join(out) + "\nE\n", encoding="utf-8")


if __name__ == "__main__":
    main()
