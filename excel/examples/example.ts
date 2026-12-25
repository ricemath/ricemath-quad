import { readFile } from "node:fs/promises";
import { load, QuadError } from "../../wasm/js/quad.js";
import { call, setEngine } from "../src/engine.ts";
import {
  defaults,
  epsilon_limit,
  simpson,
  trapezoid,
  trapezoid_x,
  weights_trapezoid_x,
  cumulative_trapezoid_x,
  cumulative_trapezoid,
  weights_simpson_x,
  simpson_x,
  cumulative_simpson_x,
  weights_between,
  trapezoid_x_u,
  simpson_x_u,
  integral_u_cov,
  integral_u_with_common,
  trapezoid_xy_u,
  peak_area_with_baseline,
} from "../src/functions.ts";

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
row("=QUAD.WEIGHTS_TRAPEZOID_X({0;1;3})", (): number[][] => weights_trapezoid_x([[0], [1], [3]]));
row("=QUAD.CUMULATIVE_TRAPEZOID_X({0;1;3},{1;2;4})", (): number[][] =>
  cumulative_trapezoid_x([[0], [1], [3]], [[1], [2], [4]]),
);
row("=QUAD.CUMULATIVE_TRAPEZOID({1;2;4},1)", (): number[][] =>
  cumulative_trapezoid([[1], [2], [4]], 1),
);
row("=QUAD.WEIGHTS_SIMPSON_X({0;1;3})", (): number[][] => weights_simpson_x([[0], [1], [3]]));
row("=QUAD.SIMPSON_X({0;1;3},{1;2;4})", (): number => simpson_x([[0], [1], [3]], [[1], [2], [4]]));
row("=QUAD.CUMULATIVE_SIMPSON_X({0;1;3},{1;2;4})", (): number[][] =>
  cumulative_simpson_x([[0], [1], [3]], [[1], [2], [4]]),
);
row("=QUAD.WEIGHTS_BETWEEN({0;1;3},0.5,2)", (): number[][] =>
  weights_between([[0], [1], [3]], 0.5, 2),
);
row("=QUAD.TRAPEZOID_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1})", (): number[][] =>
  trapezoid_x_u([[0], [1], [3]], [[1], [2], [4]], [[0.1], [0.1], [0.1]]),
);
row("=QUAD.SIMPSON_X_U({0;1;3},{1;2;4},{0.1;0.1;0.1})", (): number[][] =>
  simpson_x_u([[0], [1], [3]], [[1], [2], [4]], [[0.1], [0.1], [0.1]]),
);
row("=QUAD.INTEGRAL_U_COV({0.5;1.5;1},{1;2;4},{0.01,0,0;0,0.01,0;0,0,0.01})", (): number[][] =>
  integral_u_cov(
    [[0.5], [1.5], [1]],
    [[1], [2], [4]],
    [
      [0.01, 0, 0],
      [0, 0.01, 0],
      [0, 0, 0.01],
    ],
  ),
);
row("=QUAD.INTEGRAL_U_WITH_COMMON({0.5;1.5;1},{1;2;4},{0.1;0.1;0.1},0.05)", (): number[][] =>
  integral_u_with_common([[0.5], [1.5], [1]], [[1], [2], [4]], [[0.1], [0.1], [0.1]], 0.05),
);
row("=QUAD.TRAPEZOID_XY_U({0;1;3},{0.01;0.01;0.01},{1;2;4},{0.1;0.1;0.1})", (): number[][] =>
  trapezoid_xy_u([[0], [1], [3]], [[0.01], [0.01], [0.01]], [[1], [2], [4]], [[0.1], [0.1], [0.1]]),
);
row(
  "=QUAD.PEAK_AREA_WITH_BASELINE({0;1;2;3;4},{1;1;3;1;1},{0.1;0.1;0.1;0.1;0.1},1,3,1)",
  (): number[][] =>
    peak_area_with_baseline(
      [[0], [1], [2], [3], [4]],
      [[1], [1], [3], [1], [1]],
      [[0.1], [0.1], [0.1], [0.1], [0.1]],
      1,
      3,
      1,
    ),
);
row("=QUAD.WEIGHTS_TRAPEZOID_X({0;1;1})", (): number[][] => weights_trapezoid_x([[0], [1], [1]]));
// Inject an ABI failure to demonstrate the error mapping without a broken module.
row("=QUAD.TRAPEZOID({0;1;4},1) [injected wrapper failure]", (): number =>
  call((): never => {
    throw new QuadError(7, "unknown_error", "example wrapper failure");
  }),
);
