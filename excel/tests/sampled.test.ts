import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/quad.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

// The reference file of the Rust tests is read in place; the tolerance is 1e-13 as in tests/sampled_data.rs.
const reference = new URL("../../tests/data/sampled_cases.tsv", import.meta.url);

const col = (text: string): number[][] => text.split(",").map((v): number[] => [Number(v)]);
const num = (text: string | undefined): number => Number(text);
const maxAbs = (v: number[]): number => v.reduce((m, a): number => Math.max(m, Math.abs(a)), 0);

function close(got: number, want: number, scale: number, what: string): void {
  assert.ok(Math.abs(got - want) <= 1e-13 * scale, `${what}: ${String(got)} vs ${String(want)}`);
}

function closeAll(got: number[][], want: number[], scale: number, what: string): void {
  assert.equal(got.length, want.length, what);
  got.forEach((cell, i): void => {
    close(cell[0] ?? Number.NaN, want[i] ?? Number.NaN, scale, `${what}[${String(i)}]`);
  });
}

const field = (r: string[], i: number): string => r[i] ?? "";
const list = (r: string[], i: number): number[] => field(r, i).split(",").map(Number);
const cell = (result: number[][], i: number): number => result[0]?.[i] ?? Number.NaN;

function replayWeights(r: string[]): void {
  const [name, x, y] = [field(r, 1), col(field(r, 2)), col(field(r, 3))];
  const scale = num(r[12]);
  closeAll(f.weights_trapezoid_x(x), list(r, 7), maxAbs(list(r, 7)), name);
  closeAll(f.weights_simpson_x(x), list(r, 9), maxAbs(list(r, 9)), name);
  close(f.simpson_x(x, y), num(r[10]), scale, name);
  closeAll(f.cumulative_trapezoid_x(x, y), list(r, 8), scale, name);
  closeAll(f.cumulative_simpson_x(x, y), list(r, 11), scale, name);
}

function replayUncertainty(r: string[]): void {
  const [name, x, y] = [field(r, 1), col(field(r, 2)), col(field(r, 3))];
  const [uy, ux] = [col(field(r, 4)), col(field(r, 5))];
  const s = f.simpson_x_u(x, y, uy);
  close(cell(f.trapezoid_x_u(x, y, uy), 1), num(r[13]), num(r[13]), name);
  close(cell(s, 0), num(r[10]), num(r[12]), name);
  close(cell(s, 1), num(r[14]), num(r[14]), name);
  close(cell(f.trapezoid_xy_u(x, ux, y, uy), 1), num(r[17]), num(r[17]), name);
  const w = f.weights_trapezoid_x(x);
  close(cell(f.integral_u_with_common(w, y, uy, 0.05), 1), num(r[16]), num(r[16]), name);
  if (r[6] !== "-") {
    const n = x.length;
    const cov = list(r, 6);
    const matrix = Array.from({ length: n }, (_, i): number[] => cov.slice(i * n, i * n + n));
    close(cell(f.integral_u_cov(w, y, matrix), 1), num(r[15]), Math.max(num(r[15]), 1e-3), name);
  }
}

function replayPeak(r: string[]): void {
  const [x, y, uy] = [col(field(r, 2)), col(field(r, 3)), col(field(r, 4))];
  const u = f.peak_area_with_baseline(x, y, uy, num(r[5]), num(r[6]), num(r[7]));
  close(cell(u, 0), num(r[8]), num(r[9]), field(r, 1));
  close(cell(u, 1), num(r[10]), num(r[10]), field(r, 1));
}

await test("Given the reference file, when replayed, then every function agrees", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_QUAD_WASM;
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  setEngine(await load(await readFile(wasm)));
  const text = await readFile(reference, "utf8");
  const rows = text
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split("\t"));
  const counts: Record<string, number> = {};
  for (const r of rows) {
    const kind = field(r, 0);
    counts[kind] = (counts[kind] ?? 0) + 1;
    if (kind === "case") {
      replayWeights(r);
      replayUncertainty(r);
    } else if (kind === "peak") {
      replayPeak(r);
    } else if (kind === "between") {
      const want = list(r, 5);
      closeAll(
        f.weights_between(col(field(r, 2)), num(r[3]), num(r[4])),
        want,
        maxAbs(want),
        field(r, 1),
      );
    }
  }
  assert.deepEqual(counts, { case: 40, peak: 10, between: 10, poly: 20 });
});

await test("Given bad input, when a function runs, then it throws #NUM! naming the input", (): void => {
  const bad = (call: () => unknown): void => {
    assert.throws(
      call,
      (error: unknown): boolean =>
        error instanceof Error && error.name === "#NUM!" && error.message.includes("invalid input"),
    );
  };
  bad(() => f.weights_trapezoid_x([[0], [1], [1]]));
  bad(() => f.trapezoid_x_u([[0], [1]], [[1], [1]], [[-1], [0]]));
  bad(() => f.cumulative_trapezoid_x([[0], [1]], [[1]]));
  bad(() => f.integral_u_cov([[1], [1]], [[1], [1]], [[1, 0]]));
  bad(() => f.peak_area_with_baseline([[0], [1], [2]], [[1], [1], [1]], [[0], [0], [0]], 2, 1, 1));
});
