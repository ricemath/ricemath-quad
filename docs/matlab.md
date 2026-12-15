# MATLAB and Octave binding

## Status

Not published. Build from this checkout. The `ricemath.quad` namespace calls the
Rust C library through one MEX gateway. Octave 8 or later is required for the
Octave package. The package contains a compiled binary for the Octave ABI and
platform used to build it; rebuild it for a different platform or ABI.

## Build with Octave

From the repository root, with Rust, Python 3, Octave and its development tools
(including `mkoctfile`) installed, use the commands from the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-quad-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_quad_mex.mex
```

In Octave, from that same directory:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'), fullfile(root, 'matlab/pkg'));
run('matlab/examples/example.m');
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_quad_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
pkg('load', 'ricemath-quad');
```

`build_pkg(out_dir, mex_file)` returns the absolute path to
`ricemath-quad-<version>.tar.gz`. It rejects output paths inside the checkout.
It copies `matlab/src`, namespace wrappers, the MEX file, DESCRIPTION and both
licences into staging under `out_dir`; it generates INDEX from the wrapper
inventory (`python3 -I tools/matlab/gen_mex.py --list`). Staging is removed on
exit. COPYING is a copy of LICENSE-MIT, and LICENSE-APACHE is included alongside
it. Installation needs no compilation. To remove the installed package, use
`pkg('uninstall', '-local', 'ricemath-quad')`.

The package layout and commands follow the installed Octave manual, nodes
“Creating Packages”, “The DESCRIPTION File”, “The INDEX File”, and `help pkg`.

## Build with MATLAB

Build the static C library as above. On Linux, from the repository root in MATLAB:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_quad_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_quad_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

MATLAB is not run by the gate: no MATLAB licence is available. Its compiler and
linker setup must match the platform. MATLAB `checkcode` is an owner step (D54).
The Octave package builder and `%!test` harness are for Octave; MATLAB uses the
same namespace wrappers directly on its path.

## API

All public calls use the `ricemath.quad` prefix. The table lists every generated
wrapper and its C export. `f` is a function handle returning one real numeric
scalar for each scalar coordinate; `o` is an options struct. `a`, `b` and `dx`
use coordinate units X; `y` and callback results use Y. Integrals, `abserr`,
`resabs`, `resasc` and `epsabs` use X × Y; `epsrel`, counts, orders and codes are
dimensionless. Extrapolation values and errors use sequence term units.

| C export | MATLAB call (arguments in order) | Result / fields |
| --- | --- | --- |
| `rm_quad_options_default` | `ricemath.quad.options_default()` | `epsabs`, `epsrel` (double), `max_evaluations` (uint32) |
| `rm_quad_options_default_f32` | `ricemath.quad.options_default_f32()` | `epsabs`, `epsrel` (single), `max_evaluations` (uint32) |
| `rm_quad_gauss_legendre_order_count` | `ricemath.quad.gauss_legendre_order_count()` | supported order count (double) |
| `rm_quad_gauss_legendre_order` | `ricemath.quad.gauss_legendre_order(index)` | order at zero-based index; 0 if out of range |
| `rm_quad_pair_points` | `ricemath.quad.pair_points(pair)` | Kronrod point count; 0 for an unknown pair |
| `rm_quad_code_name` | `ricemath.quad.code_name(code)` | C code name text |
| `rm_quad_error_kind` | `ricemath.quad.error_kind(code)` | numeric error kind |
| `rm_quad_error_kind_name` | `ricemath.quad.error_kind_name(code)` | error kind text |
| `rm_quad_status_name` | `ricemath.quad.status_name(status)` | integral status name text |
| `rm_quad_version` | `ricemath.quad.version()` | version text |
| `rm_quad_gauss_legendre` | `ricemath.quad.gauss_legendre(f, a, b, n)` | integral scalar |
| `rm_quad_gauss_kronrod` | `ricemath.quad.gauss_kronrod(f, a, b, pair)` | `result`, `abserr`, `resabs`, `resasc`, `evaluations` |
| `rm_quad_qag` | `ricemath.quad.qag(f, a, b, pair, limit, o)` | integral struct |
| `rm_quad_qags` | `ricemath.quad.qags(f, a, b, limit, o)` | integral struct |
| `rm_quad_qagi` | `ricemath.quad.qagi(f, a, b, limit, o)` | integral struct |
| `rm_quad_qagp` | `ricemath.quad.qagp(f, a, b, points, limit, o)` | integral struct; `points` contains interior break points |
| `rm_quad_tanh_sinh` | `ricemath.quad.tanh_sinh(f, a, b, o)` | integral struct |
| `rm_quad_exp_sinh` | `ricemath.quad.exp_sinh(f, a, b, o)` | integral struct |
| `rm_quad_sinh_sinh` | `ricemath.quad.sinh_sinh(f, o)` | integral struct, whole real line |
| `rm_quad_romberg` | `ricemath.quad.romberg(f, a, b, o)` | integral struct |
| `rm_quad_adaptive_simpson` | `ricemath.quad.adaptive_simpson(f, a, b, o)` | integral struct |
| `rm_quad_trapezoid` | `ricemath.quad.trapezoid(y, dx)` | integral scalar |
| `rm_quad_trapezoid_x` | `ricemath.quad.trapezoid_x(x, y)` | integral scalar; matching lengths |
| `rm_quad_simpson` | `ricemath.quad.simpson(y, dx)` | integral scalar |
| `rm_quad_epsilon_limit` | `ricemath.quad.epsilon_limit(terms)` | `value`, `abserr` |

An integral struct has `value`, `abserr`, `evaluations`, `steps`, `status`.
The two counts are uint32. Floating fields and `status` are double. `status == 0`
means converged; other statuses retain the best estimate. Always check status
before using a result. These convergence statuses differ from C call error codes.
See [the C API](c-api.md) for code meanings and error detail flags.

Use `o = ricemath.quad.options_default()` then set `o.epsabs`, `o.epsrel`,
`o.max_evaluations` as needed. Adaptive `limit` is the workspace subdivision
capacity (1 through 256). Pairs 1 through 6 select 15, 21, 31, 41, 51 or 61
Kronrod points. Gauss-Legendre supports orders 1–20, 24, 32, 40, 48, 64, 96, 128.
Finite routines need finite limits; reversed limits are allowed. `qagi` needs at
least one infinite limit; `exp_sinh` needs exactly one. Samples must be finite
and nonempty. The epsilon routine takes at most 52 terms.

### Double and single

Integration, sampled data and extrapolation use the double C exports. Supply
real full double scalars and arrays; arrays are flattened in column order and
only equal element counts are required for paired slices. Callbacks receive
double and their numeric scalar return is converted to double.
There are no generated f32 integration wrappers. `options_default_f32` returns
single tolerances, but passing them to an integrator still calls the double API.

The one-argument metadata calls accept full real double or single arrays,
preserve shape, and require integer values in the C argument range (uint32 for
orders/pairs, int32 for codes/status). Numeric results preserve single/double;
text results are character arrays for scalar input and cell arrays for
nonscalar input. No-argument metadata results use double except f32 defaults.

### Output forms and errors

`result = ricemath.quad.name(...)` throws on a C error, with identifier
`ricemath:quad:<kind_name>` (for example `ricemath:quad:invalid_input` or
`ricemath:quad:non_finite_value`).
`[result, err] = ricemath.quad.name(...)` returns `err = []` on success.
On a C error it returns `result = []` and a struct containing `status` (the full
C return code), `kind_name`, `message`, `field`, `reason`, `expected`, `found`,
`index`, `expected_value`, `found_value`. Unset optional numeric details are
empty; the three count/index details are uint64 when set. Indexes are zero-based.

Gateway shape/type/arity errors still throw `ricemath:quad:invalid_input` in
both forms. User callback errors are rethrown with their original identifiers;
a nonscalar or nonnumeric callback result throws `ricemath:quad:callback`.

## Bits

Every numeric result comes from the C library; the wrappers implement no
quadrature or extrapolation arithmetic. Core arithmetic uses libm as described
in [PLAN](../PLAN.md). Host callback functions such as `exp` and `sqrt` use the
host math implementation, so their rounding can affect integration bits.
The replay compares supported fixture result lines against the Rust-produced
bits, codes and detail fields. The current `test_replay.m` checks f64 sampled-data
rows and explicitly counts the other rows as not replayed. It does not claim
coverage of callback-based or f32 integrations. See [provenance](../PROVENANCE.md)
for algorithm source and reading status.

## Lint and tests

Run the full project check from the root: `tools/gate.sh`; success ends with
`GATE GREEN`. The MATLAB steps require their tools and fail if one is missing.
They check generated files with `python3 -I tools/matlab/gen_mex.py --check`, run
MISS_HIT `mh_style`, `mh_lint`, `mh_metric --ci` (or the supported brief mode),
and lint the MEX C gateway with GCC, clang-tidy and cppcheck before building it.
MISS_HIT exceptions use `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The fixture producer and Octave runner commands are:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-quad-wasm --example catalog_results --features catalog -- --perl-replay > target/matlab/fixture_results.tsv
RICEMATH_QUAD_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`run_tests.m` runs every `matlab/tests/test_*.m` `%!test` block. `test_docs.m`
compares this example and each output line with the script, checks all wrapper
names, and detects a changed output line. `test_pkg.m` builds and installs into
a temporary prefix with temporary package list files, loads the installed
package with checkout bindings removed from the path, makes a call, uninstalls,
and isolates package settings in a child Octave process and removes temporary files
with `onCleanup`.

## Example

```matlab
% Example calls through the C library gateway.
% Copyright (c) 2026 Kevin J. Rice
options = ricemath.quad.options_default();
value = ricemath.quad.gauss_legendre(@(x) x.^2, 0, 1, 5);
fprintf('Gauss-Legendre: %.12g\n', value);
result = ricemath.quad.qags(@(x) sqrt(x), 0, 1, 50, options);
fprintf('QAGS: %.12g (status %.12g)\n', result.value, result.status);
result = ricemath.quad.exp_sinh(@(x) exp(-x), 0, Inf, options);
fprintf('Exp-sinh: %.12g\n', result.value);
value = ricemath.quad.simpson([0, 1, 4, 9, 16], 1);
fprintf('Simpson: %.12g\n', value);
result = ricemath.quad.epsilon_limit([1, 1.5, 1.75, 1.875, 1.9375]);
fprintf('Epsilon limit: %.12g\n', result.value);
[value, err] = ricemath.quad.gauss_legendre(@(x) x, 0, 1, 0);
fprintf('Invalid order: %s (status %.12g, empty result %.12g)\n', ...
        err.kind_name, err.status, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->

```text
Gauss-Legendre: 0.333333333333
QAGS: 0.666666666667 (status 0)
Exp-sinh: 1
Simpson: 21.3333333333
Epsilon limit: 2
Invalid order: invalid_input (status 3, empty result 1)
```
