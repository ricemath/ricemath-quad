# Excel add-in

## Units, precision and sources

Limits, break points and spacing use coordinate units X; callbacks and samples use
integrand units Y. Integral values, absolute error estimates and absolute tolerances
use X × Y; relative tolerances, counts, orders, pair codes and status codes are
dimensionless. Sequence limits and their errors have the units of the sequence terms.
Finite-interval routines require finite limits; `qagi` requires at least one infinite
limit and `exp_sinh` exactly one. Samples must be finite and nonempty; explicit
coordinate and sample arrays must have equal lengths. Negative or zero spacing is
allowed. See the API sections below for each surface's names and argument ranges.

Excel selects `f64` only. The core algorithms compute in the selected caller type (`f32` or `f64`), including
intermediate sums and error estimates. An f32 call is not an f64 integration rounded
at return. Computing published coefficients in f64 and rounding each once to f32 is
a separate convention: Simpson's rational factors instead use caller-type arithmetic.
Generated Gauss/Kronrod nodes and weights are stored in f64 and converted once to
the selected type (PLAN Q7). Double exponential pi constants are converted before
node transforms. Callback arithmetic in the host language has its own rounding;
rounding callback arguments and returns does not change that arithmetic.

Source, locator and reading status are recorded in the corresponding `spec/*.yaml`
files and `PROVENANCE.md` at the repository root. Unread texts use `read: none`;
missing locators remain `missing`. Descriptive route/function labels do not assert
a source reading, and a citation via another source does not claim direct reading.
The seed did not read the cited papers or the QUADPACK book.

Office.js custom functions use the WebAssembly wrapper and the Rust core.

## Status

Nothing is published: no AppSource listing or npm package. The Office.js chain
provides dispatch, fixture replay, generated metadata, a manifest, a shared runtime,
and this checked example. The XLL chain follows this chain.

## Functions

The namespace is `QUAD`. All calculations use double precision (`f64`); there is
no Excel `f32` interface. The crate assigns no physical units. Let X be coordinate
units, Y sample units, I = X × Y integral units, and L sequence limit units.

| Excel name | Arguments, units, and ranges | Result | Rust function |
| --- | --- | --- | --- |
| `QUAD.TRAPEZOID(y, dx)` | `y`: nonempty range of finite samples (Y); `dx`: finite spacing (X), including zero or negative values | Integral (I) | `trapezoid` |
| `QUAD.TRAPEZOID_X(x, y)` | `x`: nonempty finite coordinates (X), repeats and decreases allowed; `y`: finite samples (Y), same total length as `x` | Integral (I) | `trapezoid_x` |
| `QUAD.SIMPSON(y, dx)` | `y`: nonempty finite samples (Y); `dx`: finite spacing (X), including zero or negative values | Integral (I) | `simpson` |
| `QUAD.DEFAULTS()` | No arguments | One row: `epsabs` (I), `epsrel` (dimensionless), `maxEvaluations` (calls) | `Options::<f64>::default` |
| `QUAD.EPSILON_LIMIT(terms)` | `terms`: nonempty finite sequence (L), in supplied order | One row: value and estimated absolute error (L) | `EpsilonTable::push` (each term) |

Ranges flatten row by row. Prefer one row or one column when order matters.
One sample integrates to zero; Simpson with two samples uses the trapezoid rule.
An even number of Simpson samples uses the end correction described in the Rust
API. Coordinates are used in supplied order, without sorting. `DEFAULTS` and
`EPSILON_LIMIT` spill horizontally into adjacent cells; leave those cells free.
The largest finite double as an epsilon error estimate means the error is unknown.
Each epsilon call starts a fresh table; no sequence state persists between cells.

The callback functions have no Excel form: `gauss_legendre`, `gauss_kronrod`,
`qag`, `qags`, `qagi`, `tanh_sinh`, `exp_sinh`, `sinh_sinh`, `romberg`, and
`adaptive_simpson`. Excel ranges supply data, not JavaScript closures.
Use the [WebAssembly wrapper](wasm.md) to call these from JavaScript.

## Errors

| Wrapper outcome | Excel cell | Hover message |
| --- | --- | --- |
| `QuadError` with `codeName` equal to `invalid_input` or `no_value` | `#NUM!` | `invalid input: ` followed by the reason, or the wrapper message if the reason is empty |
| Any other `QuadError` | `#VALUE!` | The wrapper message, including its code name, numeric code, and reason when present |
| A non-`QuadError` exception | Passed through | The runtime handles the exception; no custom mapping is applied |

Hover over the error cell to read the message supplied through
`CustomFunctions.Error`. Empty ranges, nonfinite data or spacing, and unequal
coordinate/sample lengths are invalid inputs. `#N/A` is available in the runtime
error factory but no current dispatch path emits it. The Node example uses plain
Errors with the same cell codes and messages; Excel itself is not required.

## How it works

The manifest selects namespace `QUAD` and the long-lived shared runtime page
`excel/src/functions.html`. The page loads Office.js and `register.js`.
After `Office.onReady`, registration fetches `ricemath_quad_wasm.wasm` relative to
that script, loads the wrapper, calls `setEngine`, installs the Excel error
factory, and associates every metadata ID with its TypeScript function.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts`. Descriptions, parameters, and scalar or matrix result
shapes come from that source. Check it with:

```sh
node excel/tools/addin.mjs functions-json --check
```

The build emits JavaScript with TypeScript and copies the metadata, page,
manifest, wrapper, and built module, preserving relative paths. The wrapper
copies ranges into module memory and calls the C ABI in `capi/` through `wasm/`.
The Rust core performs the computations with `libm`; the Excel layer adds no
numerical algorithm or runtime dependency. Fixture replay compares the returned
f64 bits and mapped errors with direct Rust results. It excludes callback rows.

## Build and sideload

These are owner steps, not steps run by the gate to deploy or sideload an add-in.
Run from the repository root. The manifest URLs are placeholders for local HTTPS
sideloading, not published endpoints.

1. Install the Rust target and build the module as described in [the wasm document](wasm.md#build).
   The add-in builder expects the module at `target/wasm/ricemath_quad_wasm.wasm`;
   the wasm gate step builds and copies it there. If building manually, copy the
   release module there before building the add-in.
2. Put the host TypeScript tools on `PATH` (see below), then run:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder reports a skipped module copy if the wasm file is absent. A
   working add-in needs `target/excel/dist/excel/src/ricemath_quad_wasm.wasm`.
3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`,
   using a certificate trusted by the Excel host. Preserve the directory tree:
   the page is `https://localhost:3000/excel/src/functions.html`, the script is
   `/excel/src/register.js`, and metadata is `/excel/generated/functions.json`.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Use a host that supports custom
   functions and shared runtime, and allow the page to load before entering formulas.
5. As a separate owner check with network access and the validator installed, run
   `office-addin-manifest validate target/excel/dist/excel/manifest.xml`.
   This online check is not part of the gate. The gate validates the manifest
   locally; it does not prove that Excel will accept or load it.

## Lint and tests

Install host tools as an owner step; the gate never runs `npm install`:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different host tools prefix. The package is
private, uses erasable TypeScript, and has no runtime dependency. A lint
exception must be a single line in this form, with the specific rule and reason:

```ts
// eslint-disable-next-line <rule> -- <reason>
```

Run `nice -n 10 tools/gate.sh`. Its Excel steps are:

- `Excel: functions.json matches the JSDoc` checks generated metadata.
- `Excel: tsc --strict --noEmit` checks sources and, when Node types are installed, tests.
- `Excel: eslint (typescript-eslint strict) and prettier --check` checks strict typed lint and formatting.
- `Excel: manifest check` checks local XML resources and namespace.
- `Excel: custom functions under Node over the wasm module` runs every `excel/tests/*.test.ts`.
- `Excel: add-in build` builds the local output tree without serving or publishing it.

Steps report `SKIPPED` when required tools or the wasm build are absent.
The Node tests check dispatch, sampled and sequence fixture replay, metadata,
registration, manifest, build, and this example. No Excel installation is needed.
To run only the documentation tests after the wasm module has been built:

```sh
RICEMATH_QUAD_WASM="$PWD/target/wasm/ricemath_quad_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The documentation test checks every ID, source text, and each output line, and
verifies that changing an output line produces a failure naming its document line.
The README adds the Excel link alongside the other language bindings.

## Example

[excel/examples/example.ts](../excel/examples/example.ts) loads the module named
by its first argument, calls `setEngine`, and prints five formulas using the
sampled rules, defaults, and extrapolation modules. Numbers use 12 significant
digits; ` | ` separates columns of a spilled row. The formulas use English Excel
array constants (semicolons separate rows); local Excel separators may differ.
The sixth formula demonstrates an actual invalid input. The seventh deliberately
injects a wrapper failure through `call` to show the `#VALUE!` mapping; it is not
a failure expected from that valid formula in a working add-in.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_quad_wasm.wasm
```

The test compares the output and source below exactly with the executable example.

<!-- expected output of excel/examples/example.ts -->
```text
=QUAD.TRAPEZOID({0;1;4},1) => 3.00000000000
=QUAD.TRAPEZOID_X({0;1;3},{0;1;9}) => 10.5000000000
=QUAD.SIMPSON({0;1;4},1) => 2.66666666667
=QUAD.DEFAULTS() => 1.49000000000e-8 | 1.49000000000e-8 | 100000.000000
=QUAD.EPSILON_LIMIT({1;1.5;1.75;1.875;1.9375;1.96875}) => 2.00000000000 | 2.00000000000
=QUAD.TRAPEZOID_X({0;1},{2}) => #NUM!: invalid input: coordinates and samples must have equal lengths
=QUAD.TRAPEZOID({0;1;4},1) [injected wrapper failure] => #VALUE!: unknown_error (code 7): example wrapper failure
```

```ts
import { readFile } from "node:fs/promises";
import { load, QuadError } from "../../wasm/js/quad.js";
import { call, setEngine } from "../src/engine.ts";
import { defaults, epsilon_limit, simpson, trapezoid, trapezoid_x } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: node excel/examples/example.ts <wasm path>");
setEngine(await load(await readFile(modulePath)));

function row(formula: string, calculate: () => number | number[][]): void {
  try {
    const value = calculate();
    const cell = (number: number): string => number.toPrecision(12);
    const result =
      typeof value === "number"
        ? cell(value)
        : value.map((r) => r.map(cell).join(" | ")).join("; ");
    console.log(`${formula} => ${result}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    if (error.name !== "#NUM!" && error.name !== "#VALUE!") throw error;
    console.log(`${formula} => ${error.name}: ${error.message}`);
  }
}

row("=QUAD.TRAPEZOID({0;1;4},1)", (): number => trapezoid([[0], [1], [4]], 1));
row("=QUAD.TRAPEZOID_X({0;1;3},{0;1;9})", (): number =>
  trapezoid_x([[0], [1], [3]], [[0], [1], [9]]),
);
row("=QUAD.SIMPSON({0;1;4},1)", (): number => simpson([[0], [1], [4]], 1));
row("=QUAD.DEFAULTS()", (): number[][] => defaults());
row("=QUAD.EPSILON_LIMIT({1;1.5;1.75;1.875;1.9375;1.96875})", (): number[][] =>
  epsilon_limit([[1], [1.5], [1.75], [1.875], [1.9375], [1.96875]]),
);
row("=QUAD.TRAPEZOID_X({0;1},{2})", (): number => trapezoid_x([[0], [1]], [[2]]));
// Inject an ABI failure to demonstrate the error mapping without a broken module.
row("=QUAD.TRAPEZOID({0;1;4},1) [injected wrapper failure]", (): number =>
  call((): never => {
    throw new QuadError(7, "unknown_error", "example wrapper failure");
  }),
);
```
