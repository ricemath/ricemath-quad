import { load } from "../../wasm/js/quad.js";
import { setEngine, setErrorFactory } from "./engine.ts";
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
} from "./functions.ts";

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
  WEIGHTS_TRAPEZOID_X: weights_trapezoid_x,
  CUMULATIVE_TRAPEZOID_X: cumulative_trapezoid_x,
  CUMULATIVE_TRAPEZOID: cumulative_trapezoid,
  WEIGHTS_SIMPSON_X: weights_simpson_x,
  SIMPSON_X: simpson_x,
  CUMULATIVE_SIMPSON_X: cumulative_simpson_x,
  WEIGHTS_BETWEEN: weights_between,
  TRAPEZOID_X_U: trapezoid_x_u,
  SIMPSON_X_U: simpson_x_u,
  INTEGRAL_U_COV: integral_u_cov,
  INTEGRAL_U_WITH_COMMON: integral_u_with_common,
  TRAPEZOID_XY_U: trapezoid_xy_u,
  PEAK_AREA_WITH_BASELINE: peak_area_with_baseline,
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
