# WebAssembly module and JavaScript wrapper

## Units, precision and sources

Limits, break points and spacing use coordinate units X; callbacks and samples use
integrand units Y. Integrals, absolute errors and absolute tolerances use X × Y;
relative tolerances, counts, orders and codes are dimensionless. Sequence results
and errors use term units. Finite routines require finite limits; `qagi` requires
at least one infinite limit and `exp_sinh` exactly one. Samples must be finite and
nonempty, with matching coordinate lengths; spacing may be negative or zero.
The sections below give API names and ranges.

Core arithmetic, including sums and error estimates, uses the caller type (`f32`
or `f64`). Rounding published coefficients once from f64 to f32 is a separate
convention; Simpson's rational factors use caller-type arithmetic. Gauss/Kronrod
tables convert from f64 once (PLAN Q7); double exponential pi constants convert
before transforms. Callback arithmetic has host-language rounding even when its
arguments and returns round to the selected type.

See `spec/*.yaml` and `PROVENANCE.md` for sources and reading status. Unread papers/books use
`read: none`; absent locators use `missing`. Route labels and indirect citations do not claim direct reading.

The WebAssembly module is a thin layer over `capi/` and forwards its computations to the C ABI.
The npm package `@ricemath/quad` (`wasm/js/`) contains the module. `wasm/build-npm.sh` builds
it, and `.github/workflows/npm.yml` publishes it with npm trusted publishing on an `npm-v*` tag.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/` | done |
| 2 | JavaScript wrapper `wasm/js/` | done |
| 3 | gate step under Node | done |
| 4 | fixture replay under Node | done |
| 5 | document and example | done |

## Tests

Run `nice -n 10 tools/gate.sh`. The step
`WebAssembly: module builds; wrapper smoke test and types check under Node`
builds the release module offline and copies it to `target/wasm/ricemath_quad_wasm.wasm`.
The fixture replay step checks equal bits as described below. The step
`WebAssembly: example of docs/wasm.md, output as in the document` runs
`wasm/js/example.mjs` against the module without `catalog` and compares its output
with the expected block in this document. Changing that block makes the step fail.
These steps print `SKIPPED` when Node or the `wasm32-unknown-unknown` target is missing.

`node tools/wasm-replay/check-types.mjs <wasm path>` compares JavaScript value
exports and declaration names, checks both precision interfaces against the loaded
module, and verifies the package metadata. It uses no TypeScript compiler.

`node tools/wasm-replay/smoke.mjs <wasm path>` checks imports, both precisions,
rules, samples, errors, callback counts, nested calls and the version. It repeats
callback failures and sample allocations 20000 times to check stack and memory recovery.
Both scripts use only the Node standard library and exit with code 1 on failure.

## Install from npm

```sh
npm install @ricemath/quad
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/quad.
The package holds the module `quad.wasm`, the wrapper `quad.js` and the types `quad.d.ts`.
The source is at https://github.com/ricemath/ricemath-quad.

## Build

From the repository root, install the Rust target as an owner step, then build:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-quad-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm`.
The gate does not install the target. No wasm-bindgen, wasm-pack or npm is needed.
The gate copies the module without the `catalog` feature to
`target/wasm/ricemath_quad_wasm.wasm` for the wrapper checks and example.

## Module ABI

The only import is `env.rm_quad_host(handle: u32, x: f64) -> f64`.
It evaluates the JavaScript function identified by handle. For `rm_quad_wasm_cubature`, x is the address of the point (an array of `dimension` values of T) in module memory; the host reads it before it returns. The f32 trampoline widens x to f64 and rounds the return to f32.
One instance runs on one thread; callbacks may call the module again. Results from an inner call remain until the outer call finishes.
Read buffers before another call overwrites them. Alloc is the only allocation; a Rust panic traps as `WebAssembly.RuntimeError`.
All pointers are offsets into the module's linear memory. Strings are static and NUL terminated.

The 27 exports below use T = f64, or f32 for names ending in `_f32`.
Computational calls return an i32 code, write error on every return, and write results only for code 0.
Code 100 means `unknown_routine`; invalid routines do not call the host.

| Name | Arguments | Result | Buffer written |
|---|---|---|---|
| `rm_quad_wasm_integrate` | routine, handle: u32; a, b: f64; pair, limit: u32; epsabs, epsrel: f64; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_integrate_f32` | routine, handle: u32; a, b: f32; pair, limit: u32; epsabs, epsrel: f32; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_oscillating` | routine, handle: u32; a, b, omega: f64; epsabs, epsrel: f64; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_oscillating_f32` | routine, handle: u32; a, b, omega: f32; epsabs, epsrel: f32; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_cauchy` | routine, handle: u32; a, b, c: f64; limit: u32; epsabs, epsrel: f64; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_cauchy_f32` | routine, handle: u32; a, b, c: f32; limit: u32; epsabs, epsrel: f32; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_cubature` | handle, dimension: u32; lower, upper: *const f64; limit: u32; epsabs, epsrel: f64; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_cubature_f32` | handle, dimension: u32; lower, upper: *const f32; limit: u32; epsabs, epsrel: f32; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_gauss_legendre` | handle: u32; a, b: f64; n: u32 | i32 | scalar[0], error |
| `rm_quad_wasm_gauss_legendre_f32` | handle: u32; a, b: f32; n: u32 | i32 | scalar[0], error |
| `rm_quad_wasm_gauss_kronrod` | handle: u32; a, b: f64; pair: u32 | i32 | rule, error |
| `rm_quad_wasm_gauss_kronrod_f32` | handle: u32; a, b: f32; pair: u32 | i32 | rule, error |
| `rm_quad_wasm_sampled` | rule: u32; x, y: *const f64; n: u32; dx: f64 | i32 | scalar[0], error |
| `rm_quad_wasm_sampled_f32` | rule: u32; x, y: *const f32; n: u32; dx: f32 | i32 | scalar[0], error |
| `rm_quad_wasm_epsilon_limit` | terms: *const f64; n: u32 | i32 | scalar[0..2], error |
| `rm_quad_wasm_epsilon_limit_f32` | terms: *const f32; n: u32 | i32 | scalar[0..2], error |
| `rm_quad_wasm_alloc` | bytes: u32 | *mut u8 | none |
| `rm_quad_wasm_free` | ptr: *mut u8; bytes: u32 | void | none |
| `rm_quad_wasm_buffers` | none | *const RmQuadWasmBuffers<f64> | none |
| `rm_quad_wasm_buffers_f32` | none | *const RmQuadWasmBuffers<f32> | none |
| `rm_quad_wasm_defaults` | none | u32 max_evaluations | scalar[0..2] |
| `rm_quad_wasm_defaults_f32` | none | u32 max_evaluations | scalar[0..2] |
| `rm_quad_wasm_code_name` | code: i32 | *const c_char | none |
| `rm_quad_wasm_status_name` | status: i32 | *const c_char | none |
| `rm_quad_wasm_version` | none | *const c_char | none |
| `rm_quad_wasm_gauss_legendre_order` | index: u32 | u32 | none |
| `rm_quad_wasm_pair_points` | pair: u32 | u32 | none |

Routines: 0 qag, 1 qags, 2 qagi, 3 tanh_sinh, 4 exp_sinh, 5 sinh_sinh, 6 romberg, 7 adaptive_simpson.
Only qag uses pair; routines 0 through 2 use limit (50, 200 or 1000); sinh_sinh ignores a and b.
Cauchy routines: 0 cauchy_pv, 1 cauchy_pv_infinite (routine 1 ignores a and b). Oscillating routines: 0 ooura_sin, 1 ooura_cos, 2 filon_sin, 3 filon_cos; routines 0 and 1 ignore a and b. Cubature limit: 25, 50 or 100 boxes.
Sampled rules: 0 trapezoid(y, dx), 1 trapezoid_x(x, y), 2 simpson(y, dx).
Required input arrays must be aligned, readable for n elements, and disjoint from buffers; unused arrays are ignored.
Alloc uses alignment 8; bytes = 0 returns null. Free ignores null; other pointers require the original byte count.

| Field | f64 offset (bytes) | f32 offset (bytes) |
|---|---|---|
| integral | 0 | 0 |
| rule | 32 | 20 |
| scalar | 72 | 40 |
| error | 88 | 48 |
| total size | 208 | 156 |


## JavaScript wrapper

`wasm/js/quad.js` is an ES module for Node 22 and browsers. It exports `CODE` and
`STATUS` (frozen numeric ABI constants), `QuadError`, and `load(source)`.
`load` accepts an ArrayBuffer, a typed array of module bytes, or a compiled
WebAssembly.Module. With no argument, `load()` loads `quad.wasm` from the folder of
`quad.js` (node:fs in Node, fetch in a browser). It returns a Promise of `{ version, exports,
gaussLegendreOrders, f64, f32 }`. `exports` is the raw instance exports;
`gaussLegendreOrders` is a frozen array. The package has no dependencies.
`quad.d.ts` supplies hand-written declarations. `node --test wasm/tests/package.mjs`
packs the package, installs it in a temporary folder and calls `load()` from there.

Both precision objects have these members; `f` is a function of one number:

| Member | Arguments | Result |
|---|---|---|
| `defaults` | none | `{ epsabs, epsrel, maxEvaluations }` |
| `qag`, `qags`, `qagi` | `f, a, b, options?` | Integral |
| `tanhSinh`, `expSinh` | `f, a, b, options?` | Integral |
| `sinhSinh` | `f, options?` | Integral |
| `romberg`, `adaptiveSimpson` | `f, a, b, options?` | Integral |
| `gaussLegendre` | `f, a, b, n` | number |
| `gaussKronrod` | `f, a, b, pair` | `{ result, abserr, resabs, resasc, evaluations }` |
| `trapezoid`, `simpson` | `y, dx` | number |
| `trapezoidX` | `x, y` | number |
| `epsilonLimit` | `terms` | `{ value, abserr }` |
| `weightsTrapezoidX`, `weightsSimpsonX` | `x` | typed array of weights |
| `cumulativeTrapezoidX`, `cumulativeSimpsonX` | `x, y` | typed array of running areas |
| `cumulativeTrapezoid` | `y, dx` | typed array of running areas |
| `simpsonX` | `x, y` | number |
| `weightsBetween` | `x, a, b` | typed array of weights |
| `trapezoidXU`, `simpsonXU` | `x, y, uY` | `{ value, uncertainty }` |
| `integralUCov` | `weights, y, cov` | `{ value, uncertainty }` |
| `integralUWithCommon` | `weights, y, uY, uCommon` | `{ value, uncertainty }` |
| `trapezoidXyU` | `x, uX, y, uY` | `{ value, uncertainty }` |
| `peakAreaWithBaseline` | `x, y, uY, iStart, iEnd, nBase` | `{ value, uncertainty }` |
| `oouraSin`, `oouraCos` | `f, omega, options?` | Integral |
| `filonSin`, `filonCos` | `f, a, b, omega, options?` | Integral |
| `cauchyPv` | `f, a, b, c, options?` | Integral; principal value of `f(x) / (x - c)` |
| `cauchyPvInfinite` | `f, c, options?` | Integral; the whole line |
| `cubature` | `f, lower, upper, options?` | Integral; `f` gets one array per point |

Integral is `{ value, abserr, evaluations, steps, status }`, with status a string
such as `converged` or `evaluation_limit`. A nonconverged status is returned.
Options are `{ epsabs, epsrel, maxEvaluations, pair, limit }`; omitted fields use
`defaults()`, pair 2, and limit 50. Integer arguments must be unsigned 32-bit
integers. Infinite bounds are accepted where the core permits them.
Samples are numeric arrays or numeric typed arrays; the wrapper copies them to
allocated module memory and frees that memory even if a call fails. Empty arrays
use null pointers. `trapezoidX` requires equal lengths.

A nonzero return code throws `QuadError`, whose fields are `code`, `codeName`,
`reason`, `x`, and `value`. Its message is `codeName (code N)` followed by `: reason`
when present. Only code 2 supplies `x` and `value`; otherwise both are NaN.
Each callback call gets a distinct handle, removed in a finally block. Callbacks
may call the wrapper again; each result is read after its own export returns.
If a callback throws, the host keeps its first thrown value and returns NaN to
Wasm, then rethrows the original value after the export returns. This lets the
Wasm stack pointer recover before JavaScript sees the exception.

## Sampled data with uncertainty

The module and the wrapper have all 13 functions of `ricemath_quad::sampled` that are new in this release. Both precision objects (`f64` and `f32`) have them. The call is plain: pass arrays, get a result.

- **Inputs:** `x` is a position list in unit X. It has at least two finite numbers and rises strictly. `y` holds the measured values in unit Y, as many as `x`. `uY` and `uX` are standard uncertainties in the unit of their list; they are finite and not negative. `cov` is an n by n covariance in Y squared, read row by row. `iStart`, `iEnd` and `nBase` are sample counts that start at 0.
- **Result:** the weight and running-area functions return a typed array of the same length as the input (`Float64Array` for `f64`, `Float32Array` for `f32`). `simpsonX` returns a number. The `...U` functions return `{ value, uncertainty }` in unit X times Y.
- **Errors:** a bad list, a wrong length or a negative uncertainty throws `QuadError` with `codeName` `invalid_input` and a `reason`. An exception can not cross the module call, because these functions take no callback.
- **Module export:** one export per precision, `rm_quad_wasm_sampled_ext` and `rm_quad_wasm_sampled_ext_f32`, runs function `op` 0 to 12. It writes the result to the shared scalar buffer, or to the output array that the wrapper allocates.

```js
const area = quad.f64.trapezoidXU([0, 1, 3], [1, 2, 4], [0.1, 0.1, 0.1]);
console.log('trapezoidXU:', area.value, area.uncertainty.toPrecision(6));
console.log('cumulativeTrapezoidX:', Array.from(quad.f64.cumulativeTrapezoidX([0, 1, 3], [1, 2, 4])).join(' '));
```

The last two lines of output before `error:` in the example block below show this result. The gate checks them. `node wasm/tests/sampled.mjs` replays `tests/data/sampled_cases.tsv` with the tolerance 1e-13 and tests invalid input.

## Use from Node

Read the built module with Node's standard library and pass its bytes to `load`.
Run this ES module from the repository root (or adjust the relative paths):

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/quad.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm');
const quad = await load(bytes);
const result = quad.f64.qags(x => 1 / (1 + x * x), 0, 1);
console.log(quad.version, result.value, result.status);
```

## Rules

- One instance is for one thread. A nested call from a callback is permitted.
- An exception thrown by a callback is thrown again after the module call returns.
- A status other than `converged` is a result with the best value found, not an
  exception. Check `status` as well as `value` and `abserr`.
- A Rust panic is a `WebAssembly.RuntimeError` (a trap).
- The work area for `qag`, `qags` and `qagi` has 50, 200 or 1000 subintervals,
  selected by `limit`. Its final partition is not given to JavaScript.
- `epsilonLimit` takes all terms in one call; no table is retained between calls.
- A browser example page is not made yet.

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) prints finite and half-infinite
integrals, an f32 integral, sampled Simpson data, and the error for an unsupported
workspace limit. After the gate has built and copied the module, run:

```sh
node wasm/js/example.mjs target/wasm/ricemath_quad_wasm.wasm
```

The gate runs this example and compares its output exactly with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
qags: 0.785398163397 error 8.72e-15 evaluations 21 converged
qagi: 1.57079632679 error 2.58e-10 evaluations 45 converged
tanhSinh_f32: 0.78540 error 0.0000824 evaluations 29 converged
simpson: 41.3333333333
trapezoidXU: 7.5 0.187083
cumulativeTrapezoidX: 0 1.5 7.5
error: 3 invalid_input: limit must be 50, 200 or 1000
```

## Proof of equal bits

The gate step `WebAssembly: fixture replay under Node, same bits as the Rust core (f64 and f32)`
compares embedded case, sample and sequence fixtures with direct Rust core calls.
`wasm/examples/catalog_results.rs` emits 82 problem descriptions and 986 result rows;
`tools/wasm-replay/replay.mjs` replays them under Node and compares return codes,
value and error bits, evaluation counts, steps and status.

JavaScript `Math.*` cannot supply the bit identity guaranteed by Rust libm.
The optional `catalog` feature embeds the shared problem catalog and exports its length
and evaluator; the default module has neither catalog export. Catalog callbacks evaluate
inside the module with libm. A second callback kind uses pure JavaScript for the arithmetic-only
families `runge`, `lorentz`, `alg2` and `alg4`, preserving the catalog's operation order.
Both callback kinds pass through the JavaScript wrapper and its precision conversion.
The replay prints:

```text
wasm replay: 636 catalog calls, 108 JavaScript calls and 350 array calls with equal bits (f64 and f32)
```

The rule fixtures (`rules.tsv`) are replayed through the C library (`capi/tests/replay.rs`)
and not through the module.
