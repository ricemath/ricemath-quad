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
