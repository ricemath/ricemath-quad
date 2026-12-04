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
 * @param x Coordinates in coordinate units; nonempty and finite; repeats and decreases allowed.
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

/**
 * Return the default integration tolerances and evaluation limit.
 * @customfunction DEFAULTS
 * @returns One row: epsabs in integral units, epsrel dimensionless, maxEvaluations in calls.
 */
export function defaults(): number[][] {
  return call(() => {
    const { epsabs, epsrel, maxEvaluations } = engine().f64.defaults();
    return [[epsabs, epsrel, maxEvaluations]];
  });
}

/**
 * Extrapolate the limit of a sequence with the epsilon algorithm.
 * @customfunction EPSILON_LIMIT
 * @param terms Sequence terms in limit units, in supplied order; nonempty and finite.
 * @returns One row: value and abserr in limit units; the largest finite double means unknown error.
 */
export function epsilon_limit(terms: number[][]): number[][] {
  return call(() => {
    const { value, abserr } = engine().f64.epsilonLimit(terms.flat());
    return [[value, abserr]];
  });
}
