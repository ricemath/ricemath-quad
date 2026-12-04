import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/quad.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitList, fixtures, fromBits, requiredNumber, results } from "./lib/fixtures.ts";

type SampleFunction = (x: number[][], y: number[][] | number) => number;

function binding(rule: string): SampleFunction {
  const bound = Object.entries(functions).find(([name]) => name === rule)?.[1];
  assert.equal(typeof bound, "function", `missing custom function: ${rule}`);
  return bound as SampleFunction;
}

function range(values: number[]): number[][] {
  // A two-column shape also verifies row-by-row flattening.
  return Array.from({ length: Math.ceil(values.length / 2) }, (_, i) =>
    values.slice(i * 2, i * 2 + 2),
  );
}

test("Given no optional bits, when decoded, then the value is absent", (): void => {
  assert.equal(fromBits("-"), undefined);
  assert.deepEqual(bitList("-"), []);
  assert.ok(Object.is(requiredNumber("8000000000000000"), -0));
  assert.throws(() => fromBits("not-hex"));
});

test("Given generated fixtures, when read, then all tabular rows have fields", (): void => {
  for (const suffix of ["", "_f32"]) {
    for (const name of ["cases", "problems", "samples", "sequences", "rules"]) {
      const rows = fixtures(`${name}${suffix}.tsv`);
      assert.ok(rows.length > 0, name);
      if (name === "cases") assert.equal(rows.length, 318);
      if (name === "problems") assert.equal(rows.length, 82);
    }
  }
});

test("Given sampled members, when bound, then each has a custom function", (): void => {
  for (const rule of ["trapezoid", "trapezoid_x", "simpson"]) binding(rule);
});

test("Given Rust results, when replayed through Excel, then bits or Excel errors agree", async (t): Promise<void> => {
  const path = process.env["RICEMATH_QUAD_RESULTS"];
  assert.ok(path, "RICEMATH_QUAD_RESULTS must name the Rust results file");
  const wasm = process.env["RICEMATH_QUAD_WASM"];
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  setEngine(await load(await readFile(wasm)));
  let replayed = 0;
  let unbound = 0;
  for (const fields of results(path)) {
    if (fields[0] !== "S") {
      unbound++;
      continue;
    }
    const [, , rule = "", dx = "-", xs = "-", ys = "-", code, expected = "-"] = fields;
    const invoke = (): number =>
      rule === "trapezoid_x"
        ? binding(rule)(range(bitList(xs)), range(bitList(ys)))
        : binding(rule)(range(bitList(ys)), requiredNumber(dx));
    if (code === "0") {
      assert.ok(Object.is(invoke(), requiredNumber(expected)), `${rule}: value bits`);
    } else {
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error && error.name === (code === "3" ? "#NUM!" : "#VALUE!"),
        rule,
      );
    }
    replayed++;
  }
  assert.equal(replayed, fixtures("samples.tsv").length, "every sampled result was replayed");
  t.diagnostic(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; ${String(unbound)} unbound rows`,
  );
});
