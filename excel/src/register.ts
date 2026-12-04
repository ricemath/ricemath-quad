import { load } from "../../wasm/js/quad.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import { defaults, epsilon_limit, simpson, trapezoid, trapezoid_x } from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

/** The complete set of metadata ids and their implementations. */
export const registrations = {
  TRAPEZOID: trapezoid,
  TRAPEZOID_X: trapezoid_x,
  SIMPSON: simpson,
  DEFAULTS: defaults,
  EPSILON_LIMIT: epsilon_limit,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_quad_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`QUAD module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
