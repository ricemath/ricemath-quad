/** Core arithmetic uses the selected f32/f64 type, including intermediate sums.
 * JavaScript callbacks use number arithmetic; f32 arguments/returns are rounded at
 * the boundary. Table coefficients convert from f64 once (PLAN Q7).
 * Coordinates/spacing use X, samples/callbacks Y, integrals/abserr/epsabs X*Y;
 * epsrel/counts/codes are dimensionless; sequence results/errors use term units.
 * See docs/wasm.md for ranges and spec/*.yaml for source/read status.
 */
export declare const CODE: Readonly<{
  OK: 0; NON_FINITE_VALUE: 2; INVALID_INPUT: 3; NULL_POINTER: 5;
  PANIC: 6; UNKNOWN_ERROR: 7; UNKNOWN_ROUTINE: 100;
}>;
export declare const STATUS: Readonly<{
  CONVERGED: 0; SUBDIVISION_LIMIT: 1; ROUNDOFF: 2; BAD_INTEGRAND: 3;
  NO_CONVERGENCE: 4; DIVERGENT: 5; EVALUATION_LIMIT: 6; UNKNOWN: 7;
}>;
export declare class QuadError extends Error {
  constructor(code: number, codeName: string, reason?: string, x?: number, value?: number);
  code: number;
  codeName: string;
  x: number;
  value: number;
  reason: string;
}
export interface Options {
  epsabs?: number;
  epsrel?: number;
  maxEvaluations?: number;
  pair?: number;
  limit?: number;
}
export interface Integral {
  value: number;
  abserr: number;
  evaluations: number;
  steps: number;
  status: string;
}
export interface RuleEstimate {
  result: number;
  abserr: number;
  resabs: number;
  resasc: number;
  evaluations: number;
}
export interface Extrapolation { value: number; abserr: number; }
export type Integrand = (x: number) => number;
/** Point of a multidimensional integrand: one number per dimension. */
export type Point = number[];
export type Samples = number[] | Float64Array | Float32Array | Int32Array | Uint32Array |
  Int16Array | Uint16Array | Int8Array | Uint8Array | Uint8ClampedArray;
export interface Integrators {
  defaults(): { epsabs: number; epsrel: number; maxEvaluations: number };
  qag(f: Integrand, a: number, b: number, options?: Options): Integral;
  qags(f: Integrand, a: number, b: number, options?: Options): Integral;
  qagi(f: Integrand, a: number, b: number, options?: Options): Integral;
  tanhSinh(f: Integrand, a: number, b: number, options?: Options): Integral;
  expSinh(f: Integrand, a: number, b: number, options?: Options): Integral;
  sinhSinh(f: Integrand, options?: Options): Integral;
  romberg(f: Integrand, a: number, b: number, options?: Options): Integral;
  adaptiveSimpson(f: Integrand, a: number, b: number, options?: Options): Integral;
  /** Integral of f(x) sin(omega x) from 0 to infinity; omega is finite and above 0. */
  oouraSin(f: Integrand, omega: number, options?: Options): Integral;
  /** Integral of f(x) cos(omega x) from 0 to infinity; omega is finite and above 0. */
  oouraCos(f: Integrand, omega: number, options?: Options): Integral;
  /** Integral of f(x) sin(omega x) from a to b. */
  filonSin(f: Integrand, a: number, b: number, omega: number, options?: Options): Integral;
  /** Integral of f(x) cos(omega x) from a to b. */
  filonCos(f: Integrand, a: number, b: number, omega: number, options?: Options): Integral;
  /** Principal value of the integral of f(x) / (x - c) from a to b; a < b, and c is inside (a, b) for a true principal value. */
  cauchyPv(f: Integrand, a: number, b: number, c: number, options?: Options): Integral;
  /** Principal value of the integral of f(x) / (x - c) over the whole line. */
  cauchyPvInfinite(f: Integrand, c: number, options?: Options): Integral;
  /** Integral over the box lower..upper of 2 to 8 dimensions; options.limit is 25, 50 (default) or 100 boxes. */
  cubature(f: (x: Point) => number, lower: Samples, upper: Samples, options?: Options): Integral;
  gaussLegendre(f: Integrand, a: number, b: number, n: number): number;
  gaussKronrod(f: Integrand, a: number, b: number, pair: number): RuleEstimate;
  trapezoid(y: Samples, dx: number): number;
  trapezoidX(x: Samples, y: Samples): number;
  simpson(y: Samples, dx: number): number;
  epsilonLimit(terms: Samples): Extrapolation;
}
export interface Quad {
  version: string;
  exports: WebAssembly.Exports;
  gaussLegendreOrders: readonly number[];
  f64: Integrators;
  f32: Integrators;
}
/** With no argument, loads the quad.wasm file packaged next to quad.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Quad>;
