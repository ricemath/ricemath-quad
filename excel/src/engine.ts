import type { Quad, QuadError } from "../../wasm/js/quad.d.ts";

/** Excel error codes of the custom functions. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Quad | undefined;

/** The default factory: a plain Error whose name is the Excel code. */
let makeError: ErrorFactory = (code, message) => {
  const error = new Error(message);
  error.name = code;
  return error;
};

/** Store the loaded wasm wrapper. */
export function setEngine(quad: Quad): void {
  current = quad;
}

/** The loaded wasm wrapper; throws before `setEngine`. */
export function engine(): Quad {
  if (current === undefined) {
    throw new Error("QUAD engine is not loaded: call setEngine first");
  }
  return current;
}

/** Replace the error factory (the add-in passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

function isQuadError(error: unknown): error is QuadError {
  return error instanceof Error && error.name === "QuadError";
}

/** Run `fn`; map a `QuadError` to an Excel error, pass other exceptions. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!isQuadError(error)) {
      throw error;
    }
    if (error.codeName === "invalid_input" || error.codeName === "no_value") {
      throw makeError("#NUM!", `invalid input: ${error.reason || error.message}`);
    }
    throw makeError("#VALUE!", error.message);
  }
}
