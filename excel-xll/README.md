# Excel XLL add-in

The XLL exposes sampled-data functions as `QUAD.<ID>` worksheet functions in
64-bit Excel for Windows. It calls the C library and returns numbers or arrays.

See the [XLL guide](../docs/excel-xll.md) for the function table, build and install
steps, examples, and error values.

The [language coverage table](../docs/language-coverage.md) records the C functions
excluded by the worksheet interface. A cell cannot supply a C function callback.
The existing interface also excludes the C settings, metadata and extrapolation
helpers; their individual reasons are in the table and in
[the coverage harness](tests/harness.c).

[Coverage tests](../tests/excel_xll_coverage.rs) check the callback declarations,
the helper reasons, and the generated gap list. The C harness checks every
supported worksheet export and replays the fixture results through the XLL.
