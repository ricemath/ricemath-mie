import { MieError, STATUS } from "../../wasm/js/mie.js";
import type { Mie } from "../../wasm/js/mie.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
let current: Mie | undefined;
let errorFactory: (code: ExcelErrorCode, message: string) => Error = (code, message): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Mie): void {
  current = value;
}
export function engine(): Mie {
  if (!current) throw new Error("Mie engine has not been set");
  return current;
}
export function setErrorFactory(factory: (code: ExcelErrorCode, message: string) => Error): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof MieError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(
      code,
      [error.field, error.reason || error.kindName].filter(Boolean).join(": "),
    );
  }
}
/** An error value that a cell can hold, for a result row that is unavailable. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
