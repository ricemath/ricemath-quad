# @ricemath/quad, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-quad/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-quad/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-quad/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-quad/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-quad/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-quad/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-quad/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-quad/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-quad/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-quad/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-quad/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-quad/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-quad/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-quad/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-quad/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-quad/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-quad/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-quad/blob/main/vb/README.md)

Many problems ask for the area under a curve. For example, you know how fast water flows each second and you want the total water after one hour. That total is called an integral. Often you cannot find it with a pencil. This library finds it with a computer. You give it a function, or a list of measured values, and the two ends of the range. It gives you the number and tells you how sure it is. Engineers, scientists and programmers use it. It is written in Rust and it has pages for other languages.

The package `@ricemath/quad` runs the library as a WebAssembly module (`quad.wasm`) with a small JavaScript wrapper (`quad.js`). The wrapper computes nothing. The package has TypeScript types in `quad.d.ts`. It gives the same results as the Rust library, bit for bit.

## Install

```sh
npm install @ricemath/quad
```

- Version: 0.1.1, released on npm on 2026-12-11.
- Node 22 or later, or a browser that supports WebAssembly.
- The package is an ES module only. Use `import`, not `require`.

```js
import { load } from '@ricemath/quad';
```

## Quick start

**Node.** Get a result. `load()` returns the object `quad`. `quad.f64` works in double precision.

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.qags(f, 0, 1);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f64.simpson([1, 4, 9, 16, 25], 1).toPrecision(12));
```

```text
0.785398163397 converged
41.3333333333
```

**Error.** Both ends of `qagi` are finite, so the call throws `QuadError`.

```js
import { load, QuadError } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
try {
  quad.f64.qagi(f, 0, 1);
} catch (e) {
  if (!(e instanceof QuadError)) throw e;
  console.log(e.code, e.codeName, e.reason);
}
```

```text
3 invalid_input qagi requires distinct limits with at least one infinite limit
```

**Browser.** Call `load()` with no argument. The wrapper fetches `quad.wasm` from the URL next to `quad.js`. If your bundler moves the file, fetch it yourself and pass the bytes or a compiled module:

```js
import { load } from '@ricemath/quad';

const url = new URL('./quad.wasm', import.meta.url); // where your bundler put the file
const bytes = await (await fetch(url)).arrayBuffer();
const quad = await load(bytes); // or: await load(await WebAssembly.compileStreaming(fetch(url)))
```

## Functions

Both `quad.f64` (double precision) and `quad.f32` (single precision) have every function below, with the same call. In each call, `f` is a function of one number. X is the unit of the coordinate. Y is the unit of the values of `f` and of samples. An integral and its error use X·Y.

| Function | Purpose |
|---|---|
| [`qag`](#qag) | Adds up the area under a curve between two points, and tells you how sure it is of the answer. |
| [`qags`](#qags) | Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. |
| [`qagi`](#qagi) | Adds up the area under a curve that goes on for ever. |
| [`tanhSinh`](#tanhsinh) | Adds up the area under a curve when the curve is smooth inside but may blow up at an end. |
| [`expSinh`](#expsinh) | Adds up the area under a curve that goes on for ever on one side only. |
| [`sinhSinh`](#sinhsinh) | Adds up the area under a curve that goes on for ever on both sides. |
| [`romberg`](#romberg) | Adds up the area under a smooth curve with a few calls of `f`. |
| [`adaptiveSimpson`](#adaptivesimpson) | Adds up the area under a curve and spends more calls of `f` only where the curve bends. |
| [`gaussLegendre`](#gausslegendre) | Adds up the area under a smooth curve with a fixed number of points. |
| [`gaussKronrod`](#gausskronrod) | Adds up the area under a curve with one rule, and also tells you how far off the answer may be. |
| [`trapezoid`](#trapezoid) | Adds up the area under a line of measured values that are the same distance apart. |
| [`trapezoidX`](#trapezoidx) | Adds up the area under a line of measured values when the distance between values changes. |
| [`simpson`](#simpson) | Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. |
| [`epsilonLimit`](#epsilonlimit) | Guesses the limit of a series of numbers that get closer and closer to it. |
| [`oouraSin`](#oourasin) | Adds up the area under a curve times a sine, from 0 to for ever. |
| [`oouraCos`](#oouracos) | Adds up the area under a curve times a cosine, from 0 to for ever. |
| [`filonSin`](#filonsin) | Adds up the area under a curve times a sine between two points. |
| [`filonCos`](#filoncos) | Adds up the area under a curve times a cosine between two points. |
| [`cauchyPv`](#cauchypv) | Adds up the area under a curve divided by (x - c) between two points, when the curve goes to infinity at c and the two sides cancel. |
| [`cauchyPvInfinite`](#cauchypvinfinite) | Adds up the area under a curve divided by (x - c) over the whole line, when the two sides of c cancel. |
| [`cubature`](#cubature) | Adds up the volume under a function of 2 to 8 numbers over a box. |
| [`triangleSym2`](#trianglesym2) | Adds up a function over a triangle with a symmetric rule of degree 2. |
| [`tetrahedronSym2`](#tetrahedronsym2) | Adds up a function over a tetrahedron with a symmetric rule of degree 2. |
| [`triangleGauss`](#trianglegauss) | Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule. |
| [`tetrahedronGauss`](#tetrahedrongauss) | Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule. |
| [`defaults`](#defaults) | Gives the default accuracy settings. |

Not in this language: qagp

### `qag`

- **In plain words:** Adds up the area under a curve between two points, and tells you how sure it is of the answer. Use it when the curve is smooth and you want to pick the size of the rule yourself.

- **Call:** `quad.f64.qag(f, a, b, options?): Integral`; single precision: `quad.f32.qag(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite; reverse order allowed |
| b | `number` | X | Second end. | Finite; reverse order allowed |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| options.limit | `number` | count | Size of the work area. | 50, 200 or 1000; default 50 |
| options.pair | `number` | none | Rule size of each step. | 1 to 6 (GK15, GK21, GK31, GK41, GK51, GK61); default 2 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.qag` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.qag(f, 0, 1);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.qag(f, 0, 1).value.toPrecision(5));
```

```text
0.785398163397 converged
0.78540
```

- **Method:** It splits the interval in two where the error is largest, and repeats until the error is small enough (QUADPACK `dqag`).

### `qags`

- **In plain words:** Adds up the area under a curve between two points, even when the curve jumps or blows up at one end. Use it when the curve is rough near an end or has a sharp point.

- **Call:** `quad.f64.qags(f, a, b, options?): Integral`; single precision: `quad.f32.qags(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite; reverse order allowed |
| b | `number` | X | Second end. | Finite; reverse order allowed |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| options.limit | `number` | count | Size of the work area. | 50, 200 or 1000; default 50 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.qags` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / Math.sqrt(x);
const r = quad.f64.qags(f, 0, 1);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.qags(f, 0, 1).value.toPrecision(5));
```

```text
2.00000000000 converged
2.0000
```

- **Method:** It splits the interval and uses Wynn epsilon extrapolation to guess the limit of the sums (QUADPACK `dqags`).

### `qagi`

- **In plain words:** Adds up the area under a curve that goes on for ever. Use it when one end or both ends are infinite and the curve falls to zero.

- **Call:** `quad.f64.qagi(f, a, b, options?): Integral`; single precision: `quad.f32.qagi(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Not NaN; at least one end is infinite |
| b | `number` | X | Second end. | Not NaN; must differ from `a` |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |
| options.limit | `number` | count | Size of the work area. | 50, 200 or 1000; default 50 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN, the limits are equal, both limits are finite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.qagi` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.qagi(f, 0, Infinity);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.qagi(f, 0, Infinity).value.toPrecision(5));
```

```text
1.57079632679 converged
1.5708
```

- **Method:** It maps the infinite range to a finite one, then works as `qags` does (QUADPACK `dqagi`).

### `tanhSinh`

- **In plain words:** Adds up the area under a curve when the curve is smooth inside but may blow up at an end. It never asks `f` for a value at the ends.

- **Call:** `quad.f64.tanhSinh(f, a, b, options?): Integral`; single precision: `quad.f32.tanhSinh(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite |
| b | `number` | X | Second end. | Finite |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.tanhSinh` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => Math.log(x);
const r = quad.f64.tanhSinh(f, 0, 1);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.tanhSinh(f, 0, 1).value.toPrecision(5));
```

```text
-1.00000000000 converged
-1.0000
```

- **Method:** It changes the variable with a double exponential map so that the ends have very little weight, then uses a trapezoid sum.

### `expSinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on one side only. Use it for a tail such as the area from 0 to infinity.

- **Call:** `quad.f64.expSinh(f, a, b, options?): Integral`; single precision: `quad.f32.expSinh(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Exactly one of `a` and `b` is infinite |
| b | `number` | X | Second end. | Not NaN |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN, not exactly one limit is infinite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.expSinh` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => Math.exp(-x);
const r = quad.f64.expSinh(f, 0, Infinity);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.expSinh(f, 0, Infinity).value.toPrecision(5));
```

```text
1.00000000000 converged
1.0000
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `sinhSinh`

- **In plain words:** Adds up the area under a curve that goes on for ever on both sides. Use it for a bell curve over all numbers.

- **Call:** `quad.f64.sinhSinh(f, options?): Integral`; single precision: `quad.f32.sinhSinh(f, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.sinhSinh` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => Math.exp(-x * x);
const r = quad.f64.sinhSinh(f);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.sinhSinh(f).value.toPrecision(5));
```

```text
1.77245385091 converged
1.7725
```

- **Method:** It changes the variable with a double exponential map and uses a trapezoid sum.

### `romberg`

- **In plain words:** Adds up the area under a smooth curve with a few calls of `f`. Use it when `f` has a finite value at both ends and no sharp points.

- **Call:** `quad.f64.romberg(f, a, b, options?): Integral`; single precision: `quad.f32.romberg(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite |
| b | `number` | X | Second end. | Finite |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception. Romberg uses at most 20 levels.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.romberg` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.romberg(f, 0, 1);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.romberg(f, 0, 1).value.toPrecision(5));
```

```text
0.785398163410 converged
0.78540
```

- **Method:** It builds trapezoid sums with more and more points and improves them by Richardson extrapolation.

### `adaptiveSimpson`

- **In plain words:** Adds up the area under a curve and spends more calls of `f` only where the curve bends. Use it when the curve is flat in some places and bumpy in others.

- **Call:** `quad.f64.adaptiveSimpson(f, a, b, options?): Integral`; single precision: `quad.f32.adaptiveSimpson(f, a, b, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite |
| b | `number` | X | Second end. | Finite |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; if `epsabs` is 0, `epsrel` must be at least max(50 × EPSILON, 0.5e-28) |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count of subintervals or levels) and `status` (string: `converged`, `subdivision_limit`, `roundoff`, `bad_integrand`, `no_convergence`, `divergent`, `evaluation_limit` or `unknown`). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` is thrown when: An option is not valid, a limit is NaN or infinite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.adaptiveSimpson` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = Math.sin;
const r = quad.f64.adaptiveSimpson(f, 0, Math.PI);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.adaptiveSimpson(f, 0, Math.PI).value.toPrecision(5));
```

```text
1.99999999999 converged
2.0000
```

- **Method:** It applies Simpson's rule to each part and splits the parts that are not accurate enough.

### `gaussLegendre`

- **In plain words:** Adds up the area under a smooth curve with a fixed number of points. Use it when `f` is smooth and you know how many points you want.

- **Call:** `quad.f64.gaussLegendre(f, a, b, n): number`; single precision: `quad.f32.gaussLegendre(f, a, b, n)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite |
| b | `number` | X | Second end. | Finite |
| n | `number` | count | Number of points. | Unsigned 32-bit integer: 1 to 20, 24, 32, 40, 48, 64, 96 or 128. `quad.gaussLegendreOrders` lists them |

- **Result:** `number` (X·Y): the value of the integral.
- **Errors:** `QuadError` is thrown when: `n` is not in the list, a limit is not finite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.gaussLegendre` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
console.log(quad.f64.gaussLegendre(f, 0, 1, 8).toPrecision(12));
console.log(quad.f32.gaussLegendre(f, 0, 1, 8).toPrecision(5));
```

```text
0.785398163380
0.78540
```

- **Method:** It sums `f` at the Gauss-Legendre points, each times its weight.

### `gaussKronrod`

- **In plain words:** Adds up the area under a curve with one rule, and also tells you how far off the answer may be. Use it when you want one step and not a loop.

- **Call:** `quad.f64.gaussKronrod(f, a, b, pair): RuleEstimate`; single precision: `quad.f32.gaussKronrod(f, a, b, pair)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to integrate. | Must return a finite number |
| a | `number` | X | First end. | Finite |
| b | `number` | X | Second end. | Finite |
| pair | `number` | none | Rule size. | 1 to 6 (GK15, GK21, GK31, GK41, GK51, GK61) |

- **Result:** `RuleEstimate`: `result` (X·Y, the integral), `abserr` (X·Y, the error estimate), `resabs` (X·Y, the integral of the absolute value of `f`), `resasc` (X·Y, the deviation of the absolute value of `f` from its mean) and `evaluations` (count).
- **Errors:** `QuadError` is thrown when: A limit is not finite, or `f` returns NaN or infinity. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` is for a result of `f` that is NaN or infinity; then `x` and `value` hold the argument and the result. Make `f` return finite numbers.
- **Single precision:** `quad.f32.gaussKronrod` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.gaussKronrod(f, 0, 1, 2);
console.log(r.result.toPrecision(12), r.abserr.toExponential(2), r.evaluations);
console.log(quad.f32.gaussKronrod(f, 0, 1, 2).result.toPrecision(5));
```

```text
0.785398163397 8.72e-15 21
0.78540
```

- **Method:** It runs a Gauss rule and a Kronrod rule on the same points and compares them (QUADPACK `dqk15` to `dqk61`).

### `trapezoid`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart. Use it for readings taken every second, for example.

- **Call:** `quad.f64.trapezoid(y, dx): number`; single precision: `quad.f32.trapezoid(y, dx)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| y | `number[]` or a typed array | Y | Measured values at equal spacing. | Not empty; finite |
| dx | `number` | X | Spacing. | Finite; may be negative or zero |

- **Result:** `number` (X·Y): the area.
- **Errors:** `QuadError` is thrown when: `y` is empty, a value is not finite, or `dx` is not finite. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names.
- **Single precision:** `quad.f32.trapezoid` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const y = [1, 4, 9, 16, 25];
console.log(quad.f64.trapezoid(y, 1).toPrecision(12));
console.log(quad.f32.trapezoid(y, 1).toPrecision(5));
```

```text
42.0000000000
42.000
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `trapezoidX`

- **In plain words:** Adds up the area under a line of measured values when the distance between values changes. Use it when each reading has its own time.

- **Call:** `quad.f64.trapezoidX(x, y): number`; single precision: `quad.f32.trapezoidX(x, y)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | `number[]` or a typed array | X | Position of each value. | Finite; same length as `y`; used in the order given |
| y | `number[]` or a typed array | Y | Measured values. | Not empty; finite |

- **Result:** `number` (X·Y): the area.
- **Errors:** `QuadError` is thrown when: A list is empty, the two lists have different lengths, or a value is not finite. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names.
- **Single precision:** `quad.f32.trapezoidX` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const x = [0, 1, 3, 4];
const y = [1, 2, 4, 8];
console.log(quad.f64.trapezoidX(x, y).toPrecision(12));
console.log(quad.f32.trapezoidX(x, y).toPrecision(5));
```

```text
13.5000000000
13.500
```

- **Method:** It joins the values with straight lines and adds the areas of the strips.

### `simpson`

- **In plain words:** Adds up the area under a line of measured values that are the same distance apart, with a rule that follows curves better than `trapezoid`. Use it when the data is smooth.

- **Call:** `quad.f64.simpson(y, dx): number`; single precision: `quad.f32.simpson(y, dx)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| y | `number[]` or a typed array | Y | Measured values at equal spacing. | Not empty; finite |
| dx | `number` | X | Spacing. | Finite; may be negative or zero |

- **Result:** `number` (X·Y): the area.
- **Errors:** `QuadError` is thrown when: `y` is empty, a value is not finite, or `dx` is not finite. Code 3 `INVALID_INPUT` is for a bad argument; correct the argument that `reason` names.
- **Single precision:** `quad.f32.simpson` rounds arguments and results to 32 bits. The units, limits and errors are the same. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const y = [1, 4, 9, 16, 25];
console.log(quad.f64.simpson(y, 1).toPrecision(12));
console.log(quad.f32.simpson(y, 1).toPrecision(5));
```

```text
41.3333333333
41.333
```

- **Method:** It fits a parabola through each group of three values and adds the areas.

### `epsilonLimit`

- **In plain words:** Guesses the limit of a series of numbers that get closer and closer to it. Use it when each new term of a slow series is one more step toward the final value.

- **Call:** `quad.f64.epsilonLimit(terms): Extrapolation`; single precision: `quad.f32.epsilonLimit(terms)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| terms | `number[]` or a typed array | term unit | The terms of a sequence, in order. | Not empty; finite |

- **Result:** `Extrapolation`: `value` (term unit, the guessed limit) and `abserr` (term unit, the error estimate). An `abserr` of the largest number means unknown.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` when `terms` is empty or has a value that is not finite. Give at least one finite term.
- **Single precision:** `quad.f32.epsilonLimit` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const terms = [];
let sum = 0;
for (let k = 0; k < 8; k += 1) {
  sum += (k % 2 === 0 ? 1 : -1) / (2 * k + 1);
  terms.push(sum);
}
const r = quad.f64.epsilonLimit(terms);
console.log(r.value.toPrecision(12), r.abserr.toExponential(2));
console.log(quad.f32.epsilonLimit(terms).value.toPrecision(5));
```

```text
0.785396825397 2.45e-4
0.78540
```

- **Method:** It applies the Wynn epsilon algorithm (QUADPACK `dqelg`) to the terms so far.

### `oouraSin`

- **In plain words:** Adds up the area under f(x) times sin(omega x) from 0 to for ever. Use it for a slow wave that never stops.

- **Call:** `quad.f64.oouraSin(f, omega, options?): Integral`; single precision: `quad.f32.oouraSin(f, omega, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to multiply by the sine or cosine. | Must return a finite number |
| omega | `number` | 1/X | Angular frequency. | Finite and above 0 |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call.
- **Single precision:** `quad.f32.oouraSin` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / x;
const r = quad.f64.oouraSin(f, 1);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.oouraSin(f, 1).value.toPrecision(5));
```

```text
1.57079632679 converged
1.5708
```

- **Method:** It integrates between the zeros of the sine and extrapolates (Ooura double exponential rule).

### `oouraCos`

- **In plain words:** Adds up the area under f(x) times cos(omega x) from 0 to for ever.

- **Call:** `quad.f64.oouraCos(f, omega, options?): Integral`; single precision: `quad.f32.oouraCos(f, omega, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to multiply by the sine or cosine. | Must return a finite number |
| omega | `number` | 1/X | Angular frequency. | Finite and above 0 |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call.
- **Single precision:** `quad.f32.oouraCos` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.oouraCos(f, 2);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.oouraCos(f, 2).value.toPrecision(5));
```

```text
0.212584165794 converged
0.21258
```

- **Method:** It uses the same rule as `oouraSin`, with the cosine.

### `filonSin`

- **In plain words:** Adds up the area under f(x) times sin(omega x) between two points. Use it when the wave is fast and f is smooth.

- **Call:** `quad.f64.filonSin(f, a, b, omega, options?): Integral`; single precision: `quad.f32.filonSin(f, a, b, omega, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to multiply by the sine or cosine. | Must return a finite number |
| a | `number` | X | First end. | Finite; reverse order allowed |
| b | `number` | X | Second end. | Finite; reverse order allowed |
| omega | `number` | 1/X | Angular frequency. | Finite; 0 is allowed |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call.
- **Single precision:** `quad.f32.filonSin` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => x;
const r = quad.f64.filonSin(f, 0, Math.PI, 3);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.filonSin(f, 0, Math.PI, 3).value.toPrecision(5));
```

```text
1.04719755120 converged
1.0472
```

- **Method:** It fits f with a degree 4 curve on each panel and integrates the curve times the sine exactly; it splits a panel when the error is large.

### `filonCos`

- **In plain words:** Adds up the area under f(x) times cos(omega x) between two points.

- **Call:** `quad.f64.filonCos(f, a, b, omega, options?): Integral`; single precision: `quad.f32.filonCos(f, a, b, omega, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function to multiply by the sine or cosine. | Must return a finite number |
| a | `number` | X | First end. | Finite; reverse order allowed |
| b | `number` | X | Second end. | Finite; reverse order allowed |
| omega | `number` | 1/X | Angular frequency. | Finite; 0 is allowed |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call.
- **Single precision:** `quad.f32.filonCos` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => x * x;
const r = quad.f64.filonCos(f, 0, 3, 0);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.filonCos(f, 0, 3, 0).value.toPrecision(5));
```

```text
9.00000000000 converged
9.0000
```

- **Method:** It uses the same rule as `filonSin`, with the cosine.

### `cauchyPv`

- **In plain words:** Adds up the area under f(x) / (x - c) between a and b when the curve goes to infinity at c and the two sides cancel (the principal value). Give f without the factor 1 / (x - c).

- **Call:** `quad.f64.cauchyPv(f, a, b, c, options?): Integral`; single precision: `quad.f32.cauchyPv(f, a, b, c, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function without the factor 1 / (x - c). | Must return a finite number near c |
| a | `number` | X | Lower end. | Finite; below b |
| b | `number` | X | Upper end. | Finite |
| c | `number` | X | The pole. | Finite; not equal to a or b; outside the range the integral is an ordinary one |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count; `limit` boxes | Accuracy goals and the call budget. Omitted fields use `defaults()`. `limit` is the number of pieces (default 50). | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; `limit` unsigned integer |

- **Result:** `Integral`: `value` (X·Y, the principal value), `abserr` (X·Y, the error estimate, with the rounding-noise level near `c`), `evaluations` (count of calls of `f`; a difference quotient counts two), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call.
- **Single precision:** `quad.f32.cauchyPv` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const r = quad.f64.cauchyPv(() => 1, 0, 1, 0.25);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.cauchyPv(() => 1, 0, 1, 0.25).value.toPrecision(5));
```

```text
1.09861228867 converged
1.0986
```

- **Method:** The part within the distance d of c (d is the nearer end) is the integral from 0 to d of (f(c + t) - f(c - t)) / t. The rest is an ordinary integral. Both use `qags`.

### `cauchyPvInfinite`

- **In plain words:** Adds up the area under f(x) / (x - c) over the whole line as a principal value. Give f without the factor 1 / (x - c).

- **Call:** `quad.f64.cauchyPvInfinite(f, c, options?): Integral`; single precision: `quad.f32.cauchyPvInfinite(f, c, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number) => number` | in X, out Y | The function without the factor 1 / (x - c). | Must return a finite number; f(x) / x must fall fast enough |
| c | `number` | X | The pole. | Finite |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count; `limit` boxes | Accuracy goals and the call budget. Omitted fields use `defaults()`. `limit` is the number of pieces (default 50). | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1; `limit` unsigned integer |

- **Result:** `Integral`: `value` (X·Y, the principal value), `abserr` (X·Y, the error estimate, with the rounding-noise level near `c`), `evaluations` (count of calls of `f`; a difference quotient counts two), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call.
- **Single precision:** `quad.f32.cauchyPvInfinite` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => 1 / (1 + x * x);
const r = quad.f64.cauchyPvInfinite(f, 0.5);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.cauchyPvInfinite(f, 0.5).value.toPrecision(5));
```

```text
-1.25663706144 converged
-1.2566
```

- **Method:** It integrates (f(c + t) - f(c - t)) / t from 0 to infinity with `qagi`. For this f the value is -pi c / (1 + c^2).

### `cubature`

- **In plain words:** Adds up the volume under a function of 2 to 8 numbers over a box.

- **Call:** `quad.f64.cubature(f, lower, upper, options?): Integral`; single precision: `quad.f32.cubature(f, lower, upper, options?)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number[]) => number` | in X, out Y | The function. It gets one array with one number per dimension. | Must return a finite number |
| lower | `number[]` or a typed array | X | Lower corner of the box. | 2 to 8 finite numbers |
| upper | `number[]` or a typed array | X | Upper corner of the box. | Same length as `lower` |
| options | `Options`, optional | `epsabs` X·Y; `epsrel` none; `maxEvaluations` count | Accuracy goals and the call budget. Omitted fields use `defaults()`. | `epsabs`, `epsrel` finite and at least 0; `maxEvaluations` integer from 1 |
| options.limit | `number` | count | Number of boxes the rule may use. | 25, 50 or 100; default 50 |

- **Result:** `Integral`: `value` (X·Y, the integral), `abserr` (X·Y, the error estimate), `evaluations` (count of calls of `f`), `steps` (count) and `status` (string, `converged` when the goal is met). A status other than `converged` is a result, not an exception.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a bad argument; correct the argument that `reason` names. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged; it never crosses the module call. Code 3 is also thrown when `lower` and `upper` differ in length or are not 2 to 8 numbers long.
- **Single precision:** `quad.f32.cubature` rounds to 32 bits. The last line of the example shows it.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const f = x => x[0] * x[1];
const r = quad.f64.cubature(f, [0, 0], [1, 2]);
console.log(r.value.toPrecision(12), r.status);
console.log(quad.f32.cubature(f, [0, 0], [1, 2]).value.toPrecision(5));
```

```text
1.00000000000 converged
1.0000
```

- **Method:** It splits the box where the error is largest and applies a Genz-Malik rule to each part.

### `triangleSym2`

- **In plain words:** Adds up a function over a triangle with a symmetric rule of degree 2.

- **Call:** `quad.f64.triangleSym2(f, vertices): number`; single precision: `quad.f32.triangleSym2(f, vertices)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number[]) => number` | in X, out Y | The function. It gets one array with the coordinates of a point. | Must return a finite number |
| vertices | `number[]` or a typed array | X | The 3 corners of 2 numbers each, one corner after the other (6 numbers). | Exactly that many finite numbers |

- **Result:** `number`: the integral, in the units of `f` times area or volume.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a corner that is not finite. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged. A wrong count of vertex numbers also throws `QuadError` code 3.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const r = quad.f64.triangleSym2(x => x[0] * x[1], [0, 0, 1, 0, 0, 1]);
console.log(r.toPrecision(12));
```

```text
0.0416666666667
```

- **Method:** It uses the middle of each edge with equal weights.

### `tetrahedronSym2`

- **In plain words:** Adds up a function over a tetrahedron with a symmetric rule of degree 2.

- **Call:** `quad.f64.tetrahedronSym2(f, vertices): number`; single precision: `quad.f32.tetrahedronSym2(f, vertices)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number[]) => number` | in X, out Y | The function. It gets one array with the coordinates of a point. | Must return a finite number |
| vertices | `number[]` or a typed array | X | The 4 corners of 3 numbers each, one corner after the other (12 numbers). | Exactly that many finite numbers |

- **Result:** `number`: the integral, in the units of `f` times area or volume.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a corner that is not finite. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged. A wrong count of vertex numbers also throws `QuadError` code 3.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const r = quad.f64.tetrahedronSym2(x => x[0] + x[1] + x[2], [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1]);
console.log(r.toPrecision(12));
```

```text
0.125000000000
```

- **Method:** It uses four points with equal weights.

### `triangleGauss`

- **In plain words:** Adds up a function over a triangle by mapping a square or cube onto it and using the Gauss-Legendre rule.

- **Call:** `quad.f64.triangleGauss(f, vertices, order): number`; single precision: `quad.f32.triangleGauss(f, vertices, order)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number[]) => number` | in X, out Y | The function. It gets one array with the coordinates of a point. | Must return a finite number |
| vertices | `number[]` or a typed array | X | The 3 corners of 2 numbers each, one corner after the other (6 numbers). | Exactly that many finite numbers |
| order | `number` | count | The number of points in each direction. | An order that `gaussLegendre` has |

- **Result:** `number`: the integral, in the units of `f` times area or volume.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a corner that is not finite, or an `order` with no table. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged. A wrong count of vertex numbers also throws `QuadError` code 3.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const r = quad.f64.triangleGauss(x => x[0] * x[0] * x[1], [0, 0, 1, 0, 0, 1], 3);
console.log(r.toPrecision(12));
```

```text
0.0166666666667
```

- **Method:** It collapses one side of the unit square or cube to a point and multiplies by the factor of the map.

### `tetrahedronGauss`

- **In plain words:** Adds up a function over a tetrahedron by mapping a square or cube onto it and using the Gauss-Legendre rule.

- **Call:** `quad.f64.tetrahedronGauss(f, vertices, order): number`; single precision: `quad.f32.tetrahedronGauss(f, vertices, order)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| f | `(x: number[]) => number` | in X, out Y | The function. It gets one array with the coordinates of a point. | Must return a finite number |
| vertices | `number[]` or a typed array | X | The 4 corners of 3 numbers each, one corner after the other (12 numbers). | Exactly that many finite numbers |
| order | `number` | count | The number of points in each direction. | An order that `gaussLegendre` has |

- **Result:** `number`: the integral, in the units of `f` times area or volume.
- **Errors:** `QuadError` code 3 `INVALID_INPUT` for a corner that is not finite, or an `order` with no table. Code 2 `NON_FINITE_VALUE` when `f` returns NaN or infinity. An error that `f` throws reaches you unchanged. A wrong count of vertex numbers also throws `QuadError` code 3.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
const r = quad.f64.tetrahedronGauss(x => x[0] * x[1] * x[2], [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1], 3);
console.log(r.toPrecision(12));
```

```text
0.00138888888889
```

- **Method:** It collapses one side of the unit square or cube to a point and multiplies by the factor of the map.

### `defaults`

- **In plain words:** Gives the accuracy settings that a call uses when you give none.

- **Call:** `quad.f64.defaults(): { epsabs, epsrel, maxEvaluations }`; single precision: `quad.f32.defaults()`.
- **Inputs:** none.
- **Result:** an object. `epsabs` (X·Y) and `epsrel` (none) are numbers; `maxEvaluations` is a count.
- **Errors:** none.
- **Example:**

```js
import { load } from '@ricemath/quad';
const quad = await load();
console.log(quad.f64.defaults());
console.log(quad.f32.defaults());
```

```text
{ epsabs: 1.49e-8, epsrel: 1.49e-8, maxEvaluations: 100000 }
{
  epsabs: 0.00034500000765547156,
  epsrel: 0.00034500000765547156,
  maxEvaluations: 100000
}
```

- **Method:** It reads the default `Options` of the library for the type.

## Errors

A nonzero return code of the module throws `QuadError`. A status of an integral that is not `converged` is not an error: check `status`.

- `code`: the number in the table below.
- `codeName`: the name in the table.
- `reason`: text that names the fault, or an empty string.
- `x`, `value`: the argument and the result of `f` for code 2. For other codes both are NaN.
- `message`: `codeName (code N)`, then `: reason` when a reason exists.

| Code | Name | Cause | What to correct |
|---|---|---|---|
| 2 | `NON_FINITE_VALUE` | `f` returned NaN or infinity | Make `f` finite on the interval |
| 3 | `INVALID_INPUT` | An argument is out of range | Read `reason` and the limits of the function |
| 5 | `NULL_POINTER` | An internal pointer is null | Report it; the wrapper does not give a null |
| 6 | `PANIC` | The module caught an internal panic | Report it |
| 7 | `UNKNOWN_ERROR` | An error that has no name | Report it |
| 100 | `UNKNOWN_ROUTINE` | The wrapper does not know the routine | Use a function of this page |

If a callback throws, the wrapper throws the same value again after the module call returns. A Rust panic that the module does not catch gives a `WebAssembly.RuntimeError`.

## Number types

- `quad.f64` is double precision. `quad.f32` is single precision. The core arithmetic uses the selected type.
- JavaScript callbacks use number arithmetic. The wrapper rounds f32 arguments and results at the boundary.
- Integer arguments (`n`, `pair`, `limit`, `maxEvaluations`) must be unsigned 32-bit integers.
- Samples must be finite and not empty. They can be arrays or typed arrays.
- The work area of `qag`, `qags` and `qagi` has 50, 200 or 1000 subintervals, chosen with `limit`.
- The types are in `quad.d.ts`: `Options`, `Integral`, `RuleEstimate`, `Extrapolation`, `Integrand`, `Samples`, `QuadError`, `CODE`, `STATUS`.


The `F32` ending selects single precision on either namespace. For example,
`quad.f64.trapezoidF32` calls the same native routine as `quad.f32.trapezoid`.
Each real input, array element, option and callback result rounds to single
precision at the WebAssembly boundary, with the same rounding as `Math.fround`.
Results use single precision too, including intermediate arithmetic. Counts and
indices stay unsigned 32-bit integers. Existing names keep their behavior.

```js
import { load } from '@ricemath/quad';
const quad = await load();
console.log(quad.f64.trapezoid([0, 1, 2], 1));
console.log(quad.f64.trapezoidF32([0, 1, 2], 1));
console.log(quad.f32.trapezoid([0, 1, 2], 1));
```

```text
2
2
2
```

There is no exact ratio or integer form in this package. The shared list requests
these forms only for batch functions, which the present C and wasm boundary cannot
carry. Fractions passed to existing functions keep their existing behavior; those
functions do not compute exact fractions. Real inputs are JavaScript numbers, not
`bigint` or `{ num, den }`. In particular, `2n ** 53n + 1n` is rejected rather than
silently rounded, and a fraction with a zero denominator is rejected. Numbers
above the single-precision range become infinite and the routine reports an error
where finite inputs are required.

These forms from the shared list have no binding:

| Function | Forms | Reason |
|---|---|---|
| trapezoid_u | f32 | No uniform-grid uncertainty interface in the present C or wasm binding. |
| simpson_u | f32 | No uniform-grid uncertainty interface in the present C or wasm binding. |
| trapezoid_batch | f32, ratio, integer | No array of batch results and states in the C or wasm boundary. |
| simpson_batch | f32, ratio, integer | No array of batch results and states in the C or wasm boundary. |
| genz_malik_rule | f32 | The structured rule has Rust arrays with no existing C or wasm layout. |
| genz_malik_box | f32 | The structured box estimate has no existing C or wasm layout. |
| nested2 | f32 | No nested bound-callback and two-workspace interface in this binding. |
| nested3 | f32 | No nested bound-callback and three-workspace interface in this binding. |
| qagp | f32 | No break-point input and workspace interface in the present wasm binding. |

A dash in the shared list requests no new form. Existing `quad.f32` methods
for infinite ranges remain available, even when that list has no finite f32 example.

## Accuracy

- The results of the binding were compared with the Rust library on every test case, for single and double precision. All bits are equal.
- The Rust library was compared with independent high-precision references (60 digits) and with SciPy. The largest ratio of an error to its test tolerance in the validation report is 0.495. A ratio below 1 means that the error stayed inside the tolerance. It is not a relative error and not a promised accuracy.
- The full numbers are in the [validation report](https://github.com/ricemath/ricemath-quad/blob/main/docs/validation-report.json).

## Release notes

- **0.1.1 (2026-12-11):** first release on npm. A WebAssembly module with a JavaScript wrapper. It gives the same results as the Rust library, bit for bit.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-quad/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-quad/issues).

## Technical notes

- Every number comes from the packaged `quad.wasm` file. `quad.js` only converts values and calls.
- The full module interface (the ABI, the imports and the build steps) is in [docs/wasm.md](https://github.com/ricemath/ricemath-quad/blob/main/docs/wasm.md).
- The sources and the reading status of the methods are in `spec/*.yaml` of the repository.
- A test builds the package, runs every example block of this page and compares the output with the block after it: `node --test wasm/tests/readme.mjs`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-quad/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
