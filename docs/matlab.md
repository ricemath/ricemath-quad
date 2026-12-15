# MATLAB and Octave binding

## Status

Not published. The `ricemath.quad` namespace calls the Rust C library through one MEX gateway. The binary Octave package requires Octave 8
or later; rebuild for a different platform or ABI.

## Build with Octave

From the repository root, install Rust, Python 3, Octave and `mkoctfile`, then run the gate's build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-quad-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_quad_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_quad_mex.mex
```

In Octave, from the same directory:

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

`build_pkg(out_dir, mex_file)` returns the absolute `ricemath-quad-<version>.tar.gz` path. It rejects output inside the checkout and removes
staging under `out_dir` on exit. The archive contains `matlab/src`, namespace wrappers, the MEX file, DESCRIPTION, both licences, COPYING
(LICENSE-MIT), and INDEX generated from `python3 -I tools/matlab/gen_mex.py --list`. Installation needs no compilation; remove it with
`pkg('uninstall', '-local', 'ricemath-quad')`. See the installed Octave manual nodes “Creating Packages”, “The DESCRIPTION File”, “The INDEX
File”, and `help pkg`.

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

MATLAB is not run by the gate: no licence is available. Compiler/linker setup must match the platform. MATLAB `checkcode` is an owner step
(D54). Use the namespace wrappers directly on the MATLAB path; the package builder and `%!test` harness require Octave.

## API

Every generated wrapper and its C export appears below. `f` returns one real numeric scalar per scalar coordinate; `o` is an options struct.
Coordinates `a`, `b`, `dx` use units X; samples and callback results use Y. Integrals, absolute errors and `epsabs` use X × Y; `epsrel`,
counts, orders and codes are dimensionless. Extrapolation values/errors use sequence term units.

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


Integral structs contain `value`, `abserr`, `evaluations`, `steps`, `status`; counts are uint32, other fields double. Check status: zero
means converged; other statuses retain the best estimate. Convergence statuses differ from C call error codes; see [the C API](c-api.md) for
meanings and flags. Set tolerances and evaluation limits on `o = ricemath.quad.options_default()`. Adaptive `limit` is subdivision capacity
(1–256); pairs 1–6 select 15, 21, 31, 41, 51, 61 points. Gauss-Legendre orders are 1–20, 24, 32, 40, 48, 64, 96, 128. Finite routines
require finite limits; reversed limits are allowed. `qagi` needs at least one infinite limit, `exp_sinh` exactly one. Samples must be finite
and nonempty; epsilon accepts at most 52 terms.

### Double and single

Integration, sampled data and extrapolation call double C exports: supply real full double data. Arrays flatten in column order; paired
slices need equal element counts. Callbacks receive double and their numeric scalar returns convert to double. No f32 integration wrappers
are generated: `options_default_f32` returns single tolerances, but integrators still call the double API. One-argument metadata calls
accept real full double/single arrays, preserve shape and require integers in the C range (uint32 for orders/pairs, int32 for codes/status).
Numeric results preserve precision; text results are character arrays for scalars, cell arrays otherwise. No-argument metadata returns
double except f32 defaults.

### Output forms and errors

`result = ricemath.quad.name(...)` throws on C errors with identifier `ricemath:quad:<kind_name>` (for example `ricemath:quad:invalid_input`
or `ricemath:quad:non_finite_value`). `[result, err] = ricemath.quad.name(...)` returns `err = []` on success. On C errors, `result = []`
and `err` contains `status` (full C return code), `kind_name`, `message`, `field`, `reason`, `expected`, `found`, `index`, `expected_value`,
`found_value`. Unset optional numeric details are empty; count/index details are uint64 when set. Indexes are zero-based. Gateway
shape/type/arity errors throw `ricemath:quad:invalid_input` in both forms. Callback errors retain their identifiers; nonscalar/nonnumeric
returns throw `ricemath:quad:callback`.

## Bits

Every numeric result comes from C; wrappers implement no integration/extrapolation arithmetic. Core arithmetic uses libm
([PLAN](../PLAN.md)); host callbacks such as `exp` and `sqrt` can change bits. `test_replay.m` compares f64 sampled-data rows with
Rust-produced bits, codes and detail fields, explicitly counting other rows as not replayed; it does not cover callback or f32 integrations.
See [provenance](../PROVENANCE.md) for algorithm sources and reading status.

## Lint and tests

Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. Missing required tools fail. The MATLAB steps run `python3 -I
tools/matlab/gen_mex.py --check`, MISS_HIT `mh_style`, `mh_lint`, `mh_metric --ci` (or supported brief mode), then GCC, clang-tidy and
cppcheck on the gateway. Exceptions use `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`. The
fixture producer and Octave runner commands are:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-quad-wasm --example catalog_results --features catalog -- --perl-replay > target/matlab/fixture_results.tsv
RICEMATH_QUAD_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`run_tests.m` runs every `matlab/tests/test_*.m` block. `test_docs.m` checks script, output lines and wrapper names, including detection of
an altered output line. `test_pkg.m` builds, installs, loads and calls the package with checkout bindings removed from the path, then
uninstalls it. It isolates prefix and list settings in a child Octave process; `onCleanup` removes temporary files.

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
