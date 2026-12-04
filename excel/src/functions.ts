import { call, engine } from "./engine.ts";

/**
 * Integrate evenly spaced samples with the trapezoid rule.
 * @customfunction TRAPEZOID
 * @param y Sample values on a uniform grid, in sample units; at least one finite value.
 * @param dx Spacing between adjacent samples, in coordinate units; finite.
 * @returns The integral, in sample units times coordinate units.
 */
export function trapezoid(y: number[][], dx: number): number {
  return call(() => engine().f64.trapezoid(y.flat(), dx));
}
