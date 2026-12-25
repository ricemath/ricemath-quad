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

/** Turn a typed array into one column of cells. */
function column(values: ArrayLike<number>): number[][] {
  return Array.from(values, (v): number[] => [v]);
}

/** Turn a value and its uncertainty into one row of two cells. */
function pair({ value, uncertainty }: { value: number; uncertainty: number }): number[][] {
  return [[value, uncertainty]];
}

/**
 * Give the weight of each sample in the trapezoid area.
 * @customfunction WEIGHTS_TRAPEZOID_X
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @returns One column: the weight of each sample, in X units.
 */
export function weights_trapezoid_x(x: number[][]): number[][] {
  return call(() => column(engine().f64.weightsTrapezoidX(x.flat())));
}

/**
 * Give the running trapezoid area at uneven positions.
 * @customfunction CUMULATIVE_TRAPEZOID_X
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param y Sample values in Y units; finite; as many as x.
 * @returns One column: the area from the first position to each position, in X times Y; the first cell is 0.
 */
export function cumulative_trapezoid_x(x: number[][], y: number[][]): number[][] {
  return call(() => column(engine().f64.cumulativeTrapezoidX(x.flat(), y.flat())));
}

/**
 * Give the running trapezoid area at equal spacing.
 * @customfunction CUMULATIVE_TRAPEZOID
 * @param y Sample values in Y units; at least one; finite.
 * @param dx Spacing in X units; finite.
 * @returns One column: the area so far at each sample, in X times Y; the first cell is 0.
 */
export function cumulative_trapezoid(y: number[][], dx: number): number[][] {
  return call(() => column(engine().f64.cumulativeTrapezoid(y.flat(), dx)));
}

/**
 * Give the weight of each sample in the Simpson area at uneven positions.
 * @customfunction WEIGHTS_SIMPSON_X
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @returns One column: the weight of each sample, in X units.
 */
export function weights_simpson_x(x: number[][]): number[][] {
  return call(() => column(engine().f64.weightsSimpsonX(x.flat())));
}

/**
 * Integrate samples at uneven positions with Simpson pairs.
 * @customfunction SIMPSON_X
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param y Sample values in Y units; finite; as many as x.
 * @returns The integral, in X times Y.
 */
export function simpson_x(x: number[][], y: number[][]): number {
  return call(() => engine().f64.simpsonX(x.flat(), y.flat()));
}

/**
 * Give the running Simpson-type area at uneven positions.
 * @customfunction CUMULATIVE_SIMPSON_X
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param y Sample values in Y units; finite; as many as x.
 * @returns One column: the area from the first position to each position, in X times Y; the first cell is 0.
 */
export function cumulative_simpson_x(x: number[][], y: number[][]): number[][] {
  return call(() => column(engine().f64.cumulativeSimpsonX(x.flat(), y.flat())));
}

/**
 * Give the trapezoid weights for the area between two limits.
 * @customfunction WEIGHTS_BETWEEN
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param a Lower limit in X units; not below the first position.
 * @param b Upper limit in X units; above a; not above the last position.
 * @returns One column: the weight of each sample, in X units.
 */
export function weights_between(x: number[][], a: number, b: number): number[][] {
  return call(() => column(engine().f64.weightsBetween(x.flat(), a, b)));
}

/**
 * Integrate with the trapezoid rule and give the exact uncertainty.
 * @customfunction TRAPEZOID_X_U
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param y Sample values in Y units; finite; as many as x.
 * @param u_y Standard uncertainty of each value in Y units; finite; not negative; as many as x.
 * @returns One row: the integral and its uncertainty, in X times Y.
 */
export function trapezoid_x_u(x: number[][], y: number[][], u_y: number[][]): number[][] {
  return call(() => pair(engine().f64.trapezoidXU(x.flat(), y.flat(), u_y.flat())));
}

/**
 * Integrate with Simpson pairs and give the exact uncertainty.
 * @customfunction SIMPSON_X_U
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param y Sample values in Y units; finite; as many as x.
 * @param u_y Standard uncertainty of each value in Y units; finite; not negative; as many as x.
 * @returns One row: the integral and its uncertainty, in X times Y.
 */
export function simpson_x_u(x: number[][], y: number[][], u_y: number[][]): number[][] {
  return call(() => pair(engine().f64.simpsonXU(x.flat(), y.flat(), u_y.flat())));
}

/**
 * Give the weighted sum and its uncertainty from a full covariance matrix.
 * @customfunction INTEGRAL_U_COV
 * @param weights Weight of each sample in X units; finite.
 * @param y Sample values in Y units; finite; as many as weights.
 * @param cov Covariance matrix of the values in Y squared; n by n; read row by row; not negative on the diagonal.
 * @returns One row: the integral and its uncertainty, in X times Y.
 */
export function integral_u_cov(weights: number[][], y: number[][], cov: number[][]): number[][] {
  return call(() => pair(engine().f64.integralUCov(weights.flat(), y.flat(), cov.flat())));
}

/**
 * Give the weighted sum and its uncertainty with one shared uncertainty.
 * @customfunction INTEGRAL_U_WITH_COMMON
 * @param weights Weight of each sample in X units; finite.
 * @param y Sample values in Y units; finite; as many as weights.
 * @param u_y Independent standard uncertainty of each value in Y units; finite; not negative.
 * @param u_common Standard uncertainty shared by all values in Y units; finite; not negative.
 * @returns One row: the integral and its uncertainty, in X times Y.
 */
export function integral_u_with_common(
  weights: number[][],
  y: number[][],
  u_y: number[][],
  u_common: number,
): number[][] {
  return call(() =>
    pair(engine().f64.integralUWithCommon(weights.flat(), y.flat(), u_y.flat(), u_common)),
  );
}

/**
 * Integrate with the trapezoid rule when positions and values are uncertain.
 * @customfunction TRAPEZOID_XY_U
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param u_x Standard uncertainty of each position in X units; finite; not negative; as many as x.
 * @param y Sample values in Y units; finite; as many as x.
 * @param u_y Standard uncertainty of each value in Y units; finite; not negative; as many as x.
 * @returns One row: the integral and its uncertainty, in X times Y.
 */
export function trapezoid_xy_u(
  x: number[][],
  u_x: number[][],
  y: number[][],
  u_y: number[][],
): number[][] {
  return call(() => pair(engine().f64.trapezoidXYU(x.flat(), u_x.flat(), y.flat(), u_y.flat())));
}

/**
 * Give the area of a peak above a straight baseline, with its uncertainty.
 * @customfunction PEAK_AREA_WITH_BASELINE
 * @param x Positions in X units; at least two; finite; rising strictly.
 * @param y Sample values in Y units; finite; as many as x.
 * @param u_y Standard uncertainty of each value in Y units; finite; not negative; as many as x.
 * @param i_start First sample of the peak, counted from 0; below i_end.
 * @param i_end Last sample of the peak, counted from 0; below the sample count.
 * @param n_base Samples in each baseline group; at least 1; both groups must lie inside the data.
 * @returns One row: the peak area and its uncertainty, in X times Y.
 */
export function peak_area_with_baseline(
  x: number[][],
  y: number[][],
  u_y: number[][],
  i_start: number,
  i_end: number,
  n_base: number,
): number[][] {
  return call(() =>
    pair(engine().f64.peakAreaWithBaseline(x.flat(), y.flat(), u_y.flat(), i_start, i_end, n_base)),
  );
}
