import { numberForms } from './number-forms.js';

/** @typedef {{epsabs?: number, epsrel?: number, maxEvaluations?: number, pair?: number, limit?: number}} Options */
/** @typedef {{value: number, abserr: number, evaluations: number, steps: number, status: string}} Integral */
/** @typedef {{result: number, abserr: number, resabs: number, resasc: number, evaluations: number}} RuleEstimate */
/** @typedef {{value: number, abserr: number}} Extrapolation */
/** @typedef {(x: number) => number} Integrand */
/** @typedef {number[] | Float64Array | Float32Array | Int32Array | Uint32Array | Int16Array | Uint16Array | Int8Array | Uint8Array | Uint8ClampedArray} Samples */

/** @typedef {import('./quad.js').Integrators} Integrators */
/** @typedef {{failed: boolean, error: unknown}} CallbackFrame */
/** @typedef {(...args: number[]) => number} WasmFunction */
/** @typedef {WebAssembly.Exports & {memory: WebAssembly.Memory,
 * rm_quad_wasm_code_name: WasmFunction, rm_quad_wasm_status_name: WasmFunction,
 * rm_quad_wasm_alloc: WasmFunction, rm_quad_wasm_free: WasmFunction,
 * rm_quad_wasm_gauss_legendre_order: WasmFunction, rm_quad_wasm_version: WasmFunction}} WasmExports */

/** ABI return codes. @type {Readonly<Record<string, number>>} */
export const CODE = Object.freeze({ OK: 0, NON_FINITE_VALUE: 2, INVALID_INPUT: 3, NULL_POINTER: 5, PANIC: 6, UNKNOWN_ERROR: 7, UNKNOWN_ROUTINE: 100 });
/** Integrator status codes. @type {Readonly<Record<string, number>>} */
export const STATUS = Object.freeze({ CONVERGED: 0, SUBDIVISION_LIMIT: 1, ROUNDOFF: 2, BAD_INTEGRAND: 3, NO_CONVERGENCE: 4, DIVERGENT: 5, EVALUATION_LIMIT: 6, UNKNOWN: 7 });

/** An ABI failure, including the module's error detail. */
export class QuadError extends Error {
  /** @param {number} code @param {string} codeName @param {string} [reason]
   * @param {number} [x] @param {number} [value] */
  constructor(code, codeName, reason = '', x = NaN, value = NaN) {
    super(`${codeName} (code ${code})${reason ? ': ' + reason : ''}`);
    this.name = 'QuadError';
    this.code = code;
    this.codeName = codeName;
    this.reason = reason;
    this.x = code === CODE.NON_FINITE_VALUE ? x : NaN;
    this.value = code === CODE.NON_FINITE_VALUE ? value : NaN;
  }
}

/** Read the quad.wasm file packaged next to this file: node:fs for a file: URL (Node),
 * fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | Uint8Array>} */
async function packaged() {
  const url = new URL('./quad.wasm', import.meta.url);
  if (url.protocol === 'file:') {
    // Non-literal specifiers keep the browser bundle and the DOM-only type check free of node: modules.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    /** @type {{readFile: (path: string) => Promise<Uint8Array>}} */
    const fs = await import(fsName);
    /** @type {{fileURLToPath: (url: URL) => string}} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate caller-supplied bytes or a compiled module; with no argument, load the
 * quad.wasm file packaged next to this file. Computes nothing itself.
 * @param {BufferSource | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, gaussLegendreOrders: readonly number[], f64: Integrators, f32: Integrators}>} */
export async function load(source) {
  if (source === undefined) source = /** @type {BufferSource} */ (await packaged());
  /** @type {Map<number, Integrand>} */
  const callbacks = new Map();
  /** @type {CallbackFrame[]} */
  const frames = [];
  let nextHandle = 1;
  /** @param {number} handle @param {number} x */
  function rm_quad_host(handle, x) {
    const frame = frames[frames.length - 1];
    try {
      return Number((/** @type {Integrand} */ (callbacks.get(handle)))(x));
    } catch (error) {
      if (!frame.failed) { frame.failed = true; frame.error = error; }
      return NaN;
    }
  }
  const loaded = await WebAssembly.instantiate(source, { env: { rm_quad_host } });
  // The instantiate overload depends on whether source is bytes or a module.
  const exports = /** @type {WasmExports} */ (
    (/** @type {{instance?: WebAssembly.Instance}} */ (loaded).instance ?? loaded).exports);
  const decoder = new TextDecoder();
  /** @param {number} ptr @param {number} [length] */
  function string(ptr, length) {
    const bytes = new Uint8Array(exports.memory.buffer, ptr, length);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  /** @param {string} reason */
  function invalid(reason) { return new QuadError(CODE.INVALID_INPUT, 'invalid_input', reason); }
  /** @param {number} value */
  function uint(value) {
    if (!Number.isInteger(value) || value < 0 || value > 4294967295) {
      throw invalid('not an unsigned 32-bit integer');
    }
    return value;
  }
  /** @param {boolean} single @returns {import('./quad.js').PlainIntegrators} */
  function precision(single) {
    const suffix = single ? '_f32' : '';
    const Floats = single ? Float32Array : Float64Array;
    const width = Floats.BYTES_PER_ELEMENT;
    const ruleOffset = single ? 20 : 32;
    const scalarOffset = single ? 40 : 72;
    const errorOffset = single ? 48 : 88;
    /** @param {string} name */
    const fn = name => /** @type {WasmFunction} */ (exports['rm_quad_wasm_' + name + suffix]);
    const base = fn('buffers')();
    /** @param {number} offset @param {number} n */
    const floats = (offset, n) => new Floats(exports.memory.buffer, base + offset, n);
    /** @param {number} offset @param {number} n */
    const counts = (offset, n) => new Uint32Array(exports.memory.buffer, base + offset, n);
    /** @param {number} code */
    function check(code) {
      if (code === CODE.OK) return;
      const offset = errorOffset + (single ? 4 : 8);
      const [x, value] = floats(offset, 2);
      const reason = string(base + offset + 2 * width, 96);
      throw new QuadError(code, string(exports.rm_quad_wasm_code_name(code)), reason, x, value);
    }
    /** @template T
     * @param {Integrand} f @param {(handle: number) => number} call
     * @param {() => T} read @returns {T} */
    function callback(f, call, read) {
      const handle = uint(nextHandle++);
      /** @type {CallbackFrame} */
      const frame = { failed: false, error: undefined };
      callbacks.set(handle, f);
      frames.push(frame);
      try {
        const code = call(handle);
        if (frame.failed) throw frame.error;
        check(code);
        return read();
      } finally {
        frames.pop();
        callbacks.delete(handle);
      }
    }
    function defaults() {
      const maxEvaluations = fn('defaults')();
      const [epsabs, epsrel] = floats(scalarOffset, 2);
      return { epsabs, epsrel, maxEvaluations };
    }
    function integral() {
      const [value, abserr] = floats(0, 2);
      const [evaluations, steps] = counts(2 * width, 2);
      const statusCode = new Int32Array(exports.memory.buffer, base + 2 * width + 8, 1)[0];
      return { value, abserr, evaluations, steps, status: string(exports.rm_quad_wasm_status_name(statusCode)) };
    }
    /** @param {number} routine @param {Integrand} f
     * @param {number} a @param {number} b @param {Options} [options] */
    function integrate(routine, f, a, b, options = {}) {
      // Validate before defaults(), which is itself a module call.
      const pair = uint(options.pair === undefined ? 2 : options.pair);
      const limit = uint(options.limit === undefined ? 50 : options.limit);
      if (options.maxEvaluations !== undefined) uint(options.maxEvaluations);
      const fallback = defaults();
      return callback(f, handle => fn('integrate')(routine, handle, a, b, pair, limit,
        options.epsabs === undefined ? fallback.epsabs : options.epsabs,
        options.epsrel === undefined ? fallback.epsrel : options.epsrel,
        options.maxEvaluations === undefined ? fallback.maxEvaluations : options.maxEvaluations), integral);
    }
    /** @param {number} routine @param {Integrand} f @param {number} a @param {number} b
     * @param {number} omega @param {Options} [options] */
    function oscillating(routine, f, a, b, omega, options = {}) {
      if (options.maxEvaluations !== undefined) uint(options.maxEvaluations);
      const fallback = defaults();
      return callback(f, handle => fn('oscillating')(routine, handle, a, b, omega,
        options.epsabs === undefined ? fallback.epsabs : options.epsabs,
        options.epsrel === undefined ? fallback.epsrel : options.epsrel,
        options.maxEvaluations === undefined ? fallback.maxEvaluations : options.maxEvaluations), integral);
    }
    /** @param {number} routine @param {Integrand} f @param {number} a @param {number} b
     * @param {number} c @param {Options} [options] */
    function cauchy(routine, f, a, b, c, options = {}) {
      const limit = uint(options.limit === undefined ? 50 : options.limit);
      if (options.maxEvaluations !== undefined) uint(options.maxEvaluations);
      const fallback = defaults();
      return callback(f, handle => fn('cauchy')(routine, handle, a, b, c, limit,
        options.epsabs === undefined ? fallback.epsabs : options.epsabs,
        options.epsrel === undefined ? fallback.epsrel : options.epsrel,
        options.maxEvaluations === undefined ? fallback.maxEvaluations : options.maxEvaluations), integral);
    }
    /** Corners are a flat array of `corners * dimension` numbers, one corner after the other.
     * @param {number} routine @param {(x: number[]) => number} f @param {Samples} vertices
     * @param {number} corners @param {number} dimension @param {number} order */
    function simplex(routine, f, vertices, corners, dimension, order) {
      uint(order);
      if (len(vertices) !== corners * dimension) throw invalid('expected ' + corners * dimension + ' vertex values');
      return arrays([vertices], pv => callback(
        /** @type {Integrand} */ (at => f(Array.from(new Floats(exports.memory.buffer, at, dimension)))),
        handle => fn('simplex')(routine, handle, pv, order), () => 0), scalar);
    }
    /** @template T
     * @param {Samples[]} inputs @param {(...pointersAndLength: number[]) => number} call
     * @param {() => T} read @returns {T} */
    function arrays(inputs, call, read) {
      // Snapshot before any allocation can detach a view of module memory.
      const copies = inputs.map(input => {
        if (!Array.isArray(input) && (!ArrayBuffer.isView(input) || input instanceof DataView)) {
          throw new TypeError('expected an array of numbers or a typed array');
        }
        const copy = Array.from(input);
        if (copy.some(value => typeof value !== 'number')) throw new TypeError('expected numbers');
        return copy;
      });
      /** @type {[number, number][]} */
      const allocations = [];
      try {
        const pointers = copies.map(input => {
          const bytes = uint(input.length * width);
          if (!bytes) return 0;
          const ptr = exports.rm_quad_wasm_alloc(bytes);
          if (!ptr) throw new QuadError(CODE.NULL_POINTER, string(exports.rm_quad_wasm_code_name(CODE.NULL_POINTER)));
          allocations.push([ptr, bytes]);
          new Floats(exports.memory.buffer, ptr, input.length).set(input);
          return ptr;
        });
        check(call(...pointers, copies[0].length));
        return read();
      } finally {
        for (const [ptr, bytes] of allocations) exports.rm_quad_wasm_free(ptr, bytes);
      }
    }
    const scalar = () => floats(scalarOffset, 1)[0];
    /** Calls the sampled-data export: up to four input arrays, an optional output array of `outLength` values.
     * @template T
     * @param {number} op @param {Samples[]} inputs @param {number} n @param {number} outLength
     * @param {number[]} extra [s0, s1, i0, i1, i2] @param {(out: Float32Array | Float64Array) => T} read @returns {T} */
    function sampledCall(op, inputs, n, outLength, extra, read) {
      const copies = inputs.map(input => {
        if (!Array.isArray(input) && (!ArrayBuffer.isView(input) || input instanceof DataView)) {
          throw new TypeError('expected an array of numbers or a typed array');
        }
        const copy = Array.from(input);
        if (copy.some(value => typeof value !== 'number')) throw new TypeError('expected numbers');
        return copy;
      });
      const [s0 = 0, s1 = 0, i0 = 0, i1 = 0, i2 = 0] = extra;
      uint(i0); uint(i1); uint(i2); uint(n);
      /** @type {[number, number][]} */
      const allocations = [];
      /** @param {number} count */
      const reserve = count => {
        const bytes = uint(count * width);
        if (!bytes) return 0;
        const ptr = exports.rm_quad_wasm_alloc(bytes);
        if (!ptr) throw new QuadError(CODE.NULL_POINTER, string(exports.rm_quad_wasm_code_name(CODE.NULL_POINTER)));
        allocations.push([ptr, bytes]);
        return ptr;
      };
      try {
        const pointers = [0, 0, 0, 0];
        copies.forEach((input, k) => {
          pointers[k] = reserve(input.length);
          if (pointers[k]) new Floats(exports.memory.buffer, pointers[k], input.length).set(input);
        });
        const out = reserve(outLength);
        check(fn('sampled_ext')(op, pointers[0], pointers[1], pointers[2], pointers[3], out, n, s0, s1, i0, i1, i2));
        return read(new Floats(exports.memory.buffer, out, out ? outLength : 0).slice());
      } finally {
        for (const [ptr, bytes] of allocations) exports.rm_quad_wasm_free(ptr, bytes);
      }
    }
    /** @param {string} what @param {...number} lengths */
    function same(what, ...lengths) {
      if (lengths.some(length => length !== lengths[0])) throw invalid(what + ' must have equal lengths');
    }
    /** @param {Samples} v */
    const len = v => /** @type {ArrayLike<number>} */ (v).length;
    const pair = () => ({ value: scalar(), uncertainty: floats(scalarOffset + width, 1)[0] });
    /** @param {number} op @param {Samples[]} inputs @param {number} outLength @param {number[]} [extra] */
    const filled = (op, inputs, outLength, extra = []) => sampledCall(op, inputs, len(inputs[0]), outLength, extra, out => out);
    /** @param {number} op @param {Samples[]} inputs @param {number[]} [extra] */
    const uncertain = (op, inputs, extra = []) => sampledCall(op, inputs, len(inputs[0]), 0, extra, pair);
    return {
      defaults,
      qag: (f, a, b, options) => integrate(0, f, a, b, options),
      qags: (f, a, b, options) => integrate(1, f, a, b, options),
      qagi: (f, a, b, options) => integrate(2, f, a, b, options),
      tanhSinh: (f, a, b, options) => integrate(3, f, a, b, options),
      expSinh: (f, a, b, options) => integrate(4, f, a, b, options),
      sinhSinh: (f, options) => integrate(5, f, 0, 0, options),
      romberg: (f, a, b, options) => integrate(6, f, a, b, options),
      adaptiveSimpson: (f, a, b, options) => integrate(7, f, a, b, options),
      oouraSin: (f, omega, options) => oscillating(0, f, 0, 0, omega, options),
      oouraCos: (f, omega, options) => oscillating(1, f, 0, 0, omega, options),
      filonSin: (f, a, b, omega, options) => oscillating(2, f, a, b, omega, options),
      filonCos: (f, a, b, omega, options) => oscillating(3, f, a, b, omega, options),
      cauchyPv: (f, a, b, c, options) => cauchy(0, f, a, b, c, options),
      cauchyPvInfinite: (f, c, options) => cauchy(1, f, 0, 0, c, options),
      cubature(f, lower, upper, options = {}) {
        if (lower.length !== upper.length) throw invalid('lower and upper must have equal lengths');
        const limit = uint(options.limit === undefined ? 50 : options.limit);
        if (options.maxEvaluations !== undefined) uint(options.maxEvaluations);
        const fallback = defaults();
        return arrays([lower, upper], (pl, pu, n) => callback(
          /** @type {Integrand} */ (at => f(Array.from(new Floats(exports.memory.buffer, at, n)))),
          handle => fn('cubature')(handle, n, pl, pu, limit,
            options.epsabs === undefined ? fallback.epsabs : options.epsabs,
            options.epsrel === undefined ? fallback.epsrel : options.epsrel,
            options.maxEvaluations === undefined ? fallback.maxEvaluations : options.maxEvaluations), () => 0), integral);
      },
      triangleSym2: (f, vertices) => simplex(0, f, vertices, 3, 2, 0),
      tetrahedronSym2: (f, vertices) => simplex(1, f, vertices, 4, 3, 0),
      triangleGauss: (f, vertices, order) => simplex(2, f, vertices, 3, 2, order),
      tetrahedronGauss: (f, vertices, order) => simplex(3, f, vertices, 4, 3, order),
      gaussLegendre(f, a, b, n) {
        uint(n);
        return callback(f, h => fn('gauss_legendre')(h, a, b, n), scalar);
      },
      gaussKronrod(f, a, b, pair) {
        uint(pair);
        return callback(f, h => fn('gauss_kronrod')(h, a, b, pair), () => {
          const [result, abserr, resabs, resasc] = floats(ruleOffset, 4);
          return { result, abserr, resabs, resasc, evaluations: counts(ruleOffset + 4 * width, 1)[0] };
        });
      },
      trapezoid: (y, dx) => arrays([y], (p, n) => fn('sampled')(0, 0, p, n, dx), scalar),
      trapezoidX(x, y) {
        if (x.length !== y.length) throw invalid('coordinates and samples must have equal lengths');
        return arrays([x, y], (px, py, n) => fn('sampled')(1, px, py, n, 0), scalar);
      },
      simpson: (y, dx) => arrays([y], (p, n) => fn('sampled')(2, 0, p, n, dx), scalar),
      weightsTrapezoidX(x) { return filled(0, [x], len(x)); },
      cumulativeTrapezoidX(x, y) { same('x and y', len(x), len(y)); return filled(1, [x, y], len(x)); },
      cumulativeTrapezoid(y, dx) { return filled(2, [y], len(y), [dx]); },
      weightsSimpsonX(x) { return filled(3, [x], len(x)); },
      simpsonX(x, y) { same('x and y', len(x), len(y)); return sampledCall(4, [x, y], len(x), 0, [], scalar); },
      cumulativeSimpsonX(x, y) { same('x and y', len(x), len(y)); return filled(5, [x, y], len(x)); },
      weightsBetween(x, a, b) { return filled(6, [x], len(x), [a, b]); },
      trapezoidXU(x, y, uY) { same('x, y and uY', len(x), len(y), len(uY)); return uncertain(7, [x, y, uY]); },
      simpsonXU(x, y, uY) { same('x, y and uY', len(x), len(y), len(uY)); return sampledCall(8, [x, y, uY], len(x), len(x), [], pair); },
      integralUCov(weights, y, cov) {
        same('weights and y', len(weights), len(y));
        if (len(cov) !== len(weights) * len(weights)) throw invalid('cov must hold n * n values');
        return sampledCall(9, [weights, y, cov], len(weights), 0, [], pair);
      },
      integralUWithCommon(weights, y, uY, uCommon) {
        same('weights, y and uY', len(weights), len(y), len(uY));
        return uncertain(10, [weights, y, uY], [uCommon]);
      },
      trapezoidXyU(x, uX, y, uY) { same('x, uX, y and uY', len(x), len(uX), len(y), len(uY)); return uncertain(11, [x, uX, y, uY]); },
      peakAreaWithBaseline(x, y, uY, iStart, iEnd, nBase) {
        same('x, y and uY', len(x), len(y), len(uY));
        return uncertain(12, [x, y, uY], [0, 0, iStart, iEnd, nBase]);
      },
      epsilonLimit: terms => arrays([terms], (p, n) => fn('epsilon_limit')(p, n), () => {
        const [value, abserr] = floats(scalarOffset, 2);
        return { value, abserr };
      }),
    };
  }
  const gaussLegendreOrders = [];
  for (let i = 0, n; (n = exports.rm_quad_wasm_gauss_legendre_order(i)) !== 0; i++) gaussLegendreOrders.push(n);
  const f64 = precision(false), f32 = precision(true);
  return { version: string(exports.rm_quad_wasm_version()), exports,
    gaussLegendreOrders: Object.freeze(gaussLegendreOrders),
    f64: Object.assign(f64, numberForms(f32)), f32: Object.assign(f32, numberForms(f32)) };
}
