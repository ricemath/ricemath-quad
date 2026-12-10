# @ricemath/quad

This package calculates numerical integrals: adaptive and fixed rules, integrals of sampled data, and limits of sequences.
Every number comes from the packaged `quad.wasm` file. The JavaScript wrapper `quad.js` computes nothing.

## Install

```sh
npm install @ricemath/quad
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/quad';

const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.qags(f, 0, 1);
console.log(r.value.toPrecision(12), r.status);
// 0.785398163397 converged
console.log(quad.f64.simpson([1, 4, 9, 16, 25], 1).toPrecision(12));
// 41.3333333333
const s = quad.f32.tanhSinh(f, 0, 1);
console.log(s.value.toPrecision(5));
// 0.78540
```

## Example (browser)

Call `load()` with no argument. The wrapper fetches `quad.wasm` from the URL next to `quad.js`.
A bundler can move the file. Then fetch the file yourself and pass the bytes or a compiled module:

```js
import { load } from '@ricemath/quad';

const url = new URL('./quad.wasm', import.meta.url); // the place where your bundler put the file
const bytes = await (await fetch(url)).arrayBuffer();
const quad = await load(bytes); // or: await load(await WebAssembly.compileStreaming(fetch(url)))
```

## Functions

Both `quad.f64` and `quad.f32` have these functions. In each call, `f` is a function of one number.

| Function | Arguments | Result |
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

An Integral is `{ value, abserr, evaluations, steps, status }`. The status is a string, for example `converged` or `evaluation_limit`.
A status other than `converged` is a result, not an exception. Check `status` as well as `value`.
Options are `{ epsabs, epsrel, maxEvaluations, pair, limit }`. Omitted fields use `defaults()`, pair 2 and limit 50.
The module also exports `CODE`, `STATUS`, `QuadError` and `load`. The types are in `quad.d.ts`.

## Errors

A nonzero return code throws `QuadError`. Its fields are `code`, `codeName`, `reason`, `x` and `value`.
Only code 2 gives `x` and `value`. For other codes, both are NaN.
The message is `codeName (code N)`, followed by `: reason` when a reason exists.

| Code | Name |
|---|---|
| 2 | `NON_FINITE_VALUE` |
| 3 | `INVALID_INPUT` |
| 5 | `NULL_POINTER` |
| 6 | `PANIC` |
| 7 | `UNKNOWN_ERROR` |
| 100 | `UNKNOWN_ROUTINE` |

If a callback throws, the wrapper throws the same value again after the module call returns.
A Rust panic is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

Use `quad.f64` for double precision and `quad.f32` for single precision. Core arithmetic uses the selected type.
JavaScript callbacks use number arithmetic. The wrapper rounds f32 arguments and results at the boundary.
Limits and spacing use the coordinate unit X. Callbacks and samples use the integrand unit Y.
Integrals, absolute errors and `epsabs` use X × Y. `epsrel`, counts, orders and codes have no unit.
Results and errors of sequences use the unit of the terms.
Integer arguments must be unsigned 32-bit integers. Samples must be finite and not empty.
The work area of `qag`, `qags` and `qagi` has 50, 200 or 1000 subintervals, chosen with `limit`.

## Documentation

The full interface is in [docs/wasm.md](https://github.com/ricemath/ricemath-quad/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
