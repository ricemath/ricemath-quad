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

await test("Given the reference file, when replayed, then every function agrees", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_QUAD_WASM;
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  setEngine(await load(await readFile(wasm)));
  const text = await readFile(reference, "utf8");
  const rows = text
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split("\t"));
  let cases = 0;
  for (const r of rows) {
    const name = r[1] ?? "";
    if (r[0] === "case") {
      cases++;
      const [x, y, uy, ux] = [col(r[2] ?? ""), col(r[3] ?? ""), col(r[4] ?? ""), col(r[5] ?? "")];
      const scale = num(r[12]);
      const wT = (r[7] ?? "").split(",").map(Number);
      const wS = (r[9] ?? "").split(",").map(Number);
      closeAll(f.weights_trapezoid_x(x), wT, maxAbs(wT), name);
      closeAll(f.weights_simpson_x(x), wS, maxAbs(wS), name);
      close(f.simpson_x(x, y), num(r[10]), scale, name);
      closeAll(f.cumulative_trapezoid_x(x, y), (r[8] ?? "").split(",").map(Number), scale, name);
      closeAll(f.cumulative_simpson_x(x, y), (r[11] ?? "").split(",").map(Number), scale, name);
      close(f.trapezoid_x_u(x, y, uy)[0]?.[1] ?? Number.NaN, num(r[13]), num(r[13]), name);
      const s = f.simpson_x_u(x, y, uy)[0] ?? [];
      close(s[0] ?? Number.NaN, num(r[10]), scale, name);
      close(s[1] ?? Number.NaN, num(r[14]), num(r[14]), name);
      close(f.trapezoid_xy_u(x, ux, y, uy)[0]?.[1] ?? Number.NaN, num(r[17]), num(r[17]), name);
      const w = f.weights_trapezoid_x(x);
      close(
        f.integral_u_with_common(w, y, uy, 0.05)[0]?.[1] ?? Number.NaN,
        num(r[16]),
        num(r[16]),
        name,
      );
      if (r[6] !== "-") {
        const n = x.length;
        const cov = (r[6] ?? "").split(",").map(Number);
        const matrix = Array.from({ length: n }, (_, i): number[] => cov.slice(i * n, i * n + n));
        const ref = num(r[15]);
        close(f.integral_u_cov(w, y, matrix)[0]?.[1] ?? Number.NaN, ref, Math.max(ref, 1e-3), name);
      }
    } else if (r[0] === "peak") {
      const u =
        f.peak_area_with_baseline(
          col(r[2] ?? ""),
          col(r[3] ?? ""),
          col(r[4] ?? ""),
          num(r[5]),
          num(r[6]),
          num(r[7]),
        )[0] ?? [];
      close(u[0] ?? Number.NaN, num(r[8]), num(r[9]), name);
      close(u[1] ?? Number.NaN, num(r[10]), num(r[10]), name);
    } else if (r[0] === "between") {
      const want = (r[5] ?? "").split(",").map(Number);
      closeAll(f.weights_between(col(r[2] ?? ""), num(r[3]), num(r[4])), want, maxAbs(want), name);
    }
  }
  assert.equal(cases, 40);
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
