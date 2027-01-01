import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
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

await test("Given no optional bits, when decoded, then the value is absent", (): void => {
  assert.equal(fromBits("-"), undefined);
  assert.deepEqual(bitList("-"), []);
  assert.ok(Object.is(requiredNumber("8000000000000000"), -0));
  assert.throws(() => fromBits("not-hex"));
});

await test("Given generated fixtures, when read, then all tabular rows have fields", (): void => {
  for (const suffix of ["", "_f32"]) {
    for (const name of ["cases", "problems", "samples", "sequences", "rules"]) {
      const rows = fixtures(`${name}${suffix}.tsv`);
      assert.ok(rows.length > 0, name);
      if (name === "cases") assert.equal(rows.length, 318);
      if (name === "problems") assert.equal(rows.length, 82);
    }
  }
});

await test("Given sampled members, when bound, then each has a custom function", (): void => {
  for (const rule of ["trapezoid", "trapezoid_x", "simpson"]) binding(rule);
});

await test("Given sampled boundaries, when called, then wrapper bits and input errors agree", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_QUAD_WASM;
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  const quad = await load(await readFile(wasm));
  setEngine(quad);
  for (const x of [[2], [2, 2, 0], [0, 1, 3, 4]]) {
    const y = x.map((value) => value * value);
    assert.ok(Object.is(functions.trapezoid_x(range(x), range(y)), quad.f64.trapezoidX(x, y)));
    for (const dx of [0, -0.25, 1]) {
      assert.ok(Object.is(functions.simpson(range(y), dx), quad.f64.simpson(y, dx)));
    }
  }
  const invalid = [
    (): number => functions.trapezoid_x([], []),
    (): number => functions.trapezoid_x([[1]], [[1, 2]]),
    (): number => functions.trapezoid_x([[Number.POSITIVE_INFINITY]], [[1]]),
    (): number => functions.trapezoid_x([[1]], [[Number.NaN]]),
    (): number => functions.simpson([], 1),
    (): number => functions.simpson([[Number.NaN]], 1),
    (): number => functions.simpson([[1]], Number.POSITIVE_INFINITY),
  ];
  for (const invoke of invalid) {
    assert.throws(
      invoke,
      (error: unknown): boolean => error instanceof Error && error.name === "#NUM!",
    );
  }
});

function checkBindings(members: string[], available: Record<string, unknown>): void {
  const declarations = readFileSync(new URL("../../wasm/js/quad.d.ts", import.meta.url), "utf8");
  const callbacks = new Set(
    Array.from(
      declarations.matchAll(/  (\w+)\(f: (?:Integrand|\(x: Point\) => number)/g),
      (m) => m[1],
    ),
  );
  const singleForms = new Set(Array.from(declarations.matchAll(/  (\w+F32)\(/g), (m) => m[1]));
  for (const member of members) {
    // Worksheets use double precision; each declared F32 alias shares its base binding.
    if (singleForms.has(member)) {
      assert.ok(members.includes(member.slice(0, -3)), `missing base for: ${member}`);
      continue;
    }
    if (callbacks.has(member)) continue;
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.equal(typeof available[name], "function", `missing custom function: ${member}`);
  }
}

await test("Given a missing binding, when checked, then the wrapper member is named", (): void => {
  assert.throws(() => {
    checkBindings(["epsilonLimit"], {});
  }, /missing custom function: epsilonLimit/);
});

await test("Given F32 aliases, when excluded, then the base still needs a custom function", (): void => {
  assert.throws(() => {
    checkBindings(["trapezoid", "trapezoidF32"], {});
  }, /missing custom function: trapezoid/);
  assert.throws(() => {
    checkBindings(["trapezoidF32"], {});
  }, /missing base for: trapezoidF32/);
  checkBindings(["trapezoid", "trapezoidF32"], { trapezoid: functions.trapezoid });
});

await test("Given wrapper members, when checked, then each non-callback has one custom function", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_QUAD_WASM;
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  const quad = await load(await readFile(wasm));
  checkBindings(Object.keys(quad.f64), functions);
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = Array.from(source.matchAll(/@customfunction (\w+)/g), (m) => m[1]);
  assert.deepEqual(
    ids.sort(),
    Object.keys(functions)
      .map((name) => name.toUpperCase())
      .sort(),
  );
  setEngine(quad);
  const expected = quad.f64.defaults();
  assert.deepEqual(functions.defaults(), [
    [expected.epsabs, expected.epsrel, expected.maxEvaluations],
  ]);
});

function replay(fields: string[]): void {
  const sequence = fields[0] === "Q";
  const rule = sequence ? "epsilon_limit" : (fields[2] ?? "");
  const invoke = (): number | number[][] => {
    if (sequence) return functions.epsilon_limit(range(bitList(fields[2] ?? "-")));
    return rule === "trapezoid_x"
      ? binding(rule)(range(bitList(fields[4] ?? "-")), range(bitList(fields[5] ?? "-")))
      : binding(rule)(range(bitList(fields[5] ?? "-")), requiredNumber(fields[3] ?? "-"));
  };
  const code = fields[sequence ? 3 : 6];
  if (code !== "0") {
    assert.throws(
      invoke,
      (error: unknown): boolean =>
        error instanceof Error && error.name === (code === "3" ? "#NUM!" : "#VALUE!"),
      rule,
    );
    return;
  }
  const expected = sequence
    ? [[requiredNumber(fields[4] ?? "-"), requiredNumber(fields[5] ?? "-")]]
    : requiredNumber(fields[7] ?? "-");
  assert.deepEqual(invoke(), expected, `${rule}: value bits and field order`);
}

await test("Given Rust results, when replayed through Excel, then bits or Excel errors agree", async (t): Promise<void> => {
  const path = process.env.RICEMATH_QUAD_RESULTS;
  assert.ok(path, "RICEMATH_QUAD_RESULTS must name the Rust results file");
  const wasm = process.env.RICEMATH_QUAD_WASM;
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  const quad = await load(await readFile(wasm));
  setEngine(quad);
  checkBindings(Object.keys(quad.f64), functions);
  let sampled = 0;
  let sequences = 0;
  let callbacks = 0;
  for (const fields of results(path)) {
    if (fields[0] === "C") {
      callbacks++;
      continue;
    }
    replay(fields);
    if (fields[0] === "S") sampled++;
    else sequences++;
  }
  assert.equal(sampled, fixtures("samples.tsv").length, "every sampled result was replayed");
  assert.equal(sequences, fixtures("sequences.tsv").length, "every sequence result was replayed");
  assert.equal(callbacks, fixtures("cases.tsv").length, "every callback result was counted");
  t.diagnostic(
    `Excel replay: ${String(sampled + sequences)} f64 rows with equal bits or mapped errors; ${String(callbacks)} callback rows excluded; 0 unbound non-callback rows`,
  );
});
