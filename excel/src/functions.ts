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

/**
 * Integrate samples at explicit coordinates with the trapezoid rule.
 * @customfunction TRAPEZOID_X
 * @param x Coordinates in coordinate units; nonempty and finite, in supplied order.
 * @param y Sample values in sample units; finite and the same nonzero length as x.
 * @returns The integral, in sample units times coordinate units.
 */
export function trapezoid_x(x: number[][], y: number[][]): number {
  return call(() => engine().f64.trapezoidX(x.flat(), y.flat()));
}

/**
 * Integrate evenly spaced samples with Simpson's rule.
 * @customfunction SIMPSON
 * @param y Sample values on a uniform grid, in sample units; at least one finite value.
 * @param dx Adjacent spacing in coordinate units; finite, including zero or negative values.
 * @returns The integral, in sample units times coordinate units.
 */
export function simpson(y: number[][], dx: number): number {
  return call(() => engine().f64.simpson(y.flat(), dx));
}
