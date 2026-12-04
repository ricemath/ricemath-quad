import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/quad.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { trapezoid } from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_QUAD_WASM;

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("RICEMATH_QUAD_WASM is set", (): void => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_QUAD_WASM must name the module");
});

await test("trapezoid equals the wrapper f64 member bit for bit", async (): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_QUAD_WASM must name the module");
  const quad = await load(await readFile(wasmPath));
  setEngine(quad);
  const cases: [number[][], number][] = [
    [[[0], [1], [2]], 1],
    [[[0.1, 0.2, 0.7]], 0.3],
    [[[5]], 2],
    [
      [
        [1, 4],
        [9, 16],
      ],
      -0.25,
    ],
  ];
  for (const [y, dx] of cases) {
    const expected = quad.f64.trapezoid(y.flat(), dx);
    assert.ok(Object.is(trapezoid(y, dx), expected), `y=${JSON.stringify(y)} dx=${String(dx)}`);
  }
});

await test("an invalid input throws #NUM! naming the input", async (): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_QUAD_WASM must name the module");
  setEngine(await load(await readFile(wasmPath)));
  assert.throws(
    () => trapezoid([[1, 2, 3]], Number.NaN),
    (error: unknown): boolean =>
      error instanceof Error && error.name === "#NUM!" && error.message.includes("invalid input"),
  );
  assert.throws(
    () => trapezoid([], 1),
    (error: unknown): boolean => error instanceof Error && error.name === "#NUM!",
  );
});

await test("other exceptions pass through call", (): void => {
  assert.throws(
    () =>
      call((): number => {
        throw new RangeError("plain");
      }),
    RangeError,
  );
});
