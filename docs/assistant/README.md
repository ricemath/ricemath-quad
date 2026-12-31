# Function descriptions for assistants

`functions.json` describes the plain functions in `pyrmathquad.__all__`.
It groups lower precision and uncertainty forms with their base function.
`questions.tsv` checks how well a word search finds these functions from ordinary questions.
Each question must retrieve its intended function among the first three results.

Inputs and outputs use symbolic units from `docs/python.md` and the function pages:
X is a position or time, Y is a measured value, and X*Y is an area.
The unit `1` means dimensionless; `sequence` means the units of the supplied terms.
An options record has mixed units, described in its input meaning.
For principal values the callback supplies the numerator of f(x)/(x-c).
The formula in `docs/methods/principal_value.md` therefore gives a result in Y:
the denominator in X cancels the integration coordinate in X.

A source is a work key from `docs/bibliography/works.toml`, `derivation`, or `definition`.
This classification follows `docs/bibliography/functions.toml` and the method pages.
It does not change their source-reading status.
Spreadsheet names come from `docs/excel.md` and `docs/excel-xll.md`.
`whole_task` is false for reusable weights and settings, which prepare another calculation.

Examples contain JSON arguments. Callback arguments select a documented example from a
small fixed set: `cube` is x*x*x, `decay` is exp(-x), `gaussian` is exp(-x*x), and
`constant` is 1. The strings `inf` and `-inf` represent infinite endpoints.
No callback string is evaluated as code. Records are stored as objects of fields;
sequences and result pairs are stored as JSON arrays.

After building the C library, regenerate example results and the package copy with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathquad --write
```

Set `RICEMATH_QUAD_LIB` when the library is outside its default build location.
Review every changed result against the function page. The checker without an option
checks inventory, input names, examples, package equality, and search results.
Its `--self-test` mode verifies that omitted functions, changed example results,
and failed searches are detected.

The Python resource test also opens `assistant.json` through `importlib.resources.files`.
The gate runs that test against an installed wheel as well as checking both Python backends.
