import { MieError, STATUS } from "../../wasm/js/mie.js";
import type { Complex } from "../../wasm/js/mie.js";
import { call, engine } from "./engine.ts";

function index(m: number[][]): Complex {
  if (m.length !== 1 || m[0]?.length !== 2) {
    throw new MieError(STATUS.INVALID_INPUT, "invalid_input", "m", "expected one row: re, im");
  }
  const [re, im] = m[0];
  if (re === undefined || im === undefined) {
    throw new MieError(STATUS.INVALID_INPUT, "invalid_input", "m", "missing re or im");
  }
  return { re, im };
}
function rows(a: Complex[], b: Complex[]): number[][] {
  return a.map((z, i): number[] => {
    const other = b[i];
    if (!other) throw new Error("Missing paired coefficient");
    return [z.re, z.im, other.re, other.im];
  });
}
/**
 * Number of Mie series terms.
 * @customfunction TERMS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @returns Dimensionless integer term count.
 */
export function terms(x: number): number {
  return call(() => engine().f64.terms(x));
}
/**
 * Number of complex values required for series workspace.
 * @customfunction WORK_LEN
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @returns Dimensionless integer work length, twice the term count.
 */
export function work_len(x: number): number {
  return call(() => engine().f64.workLen(x));
}
/**
 * External Mie coefficients in increasing order from n = 1.
 * @customfunction COEFFICIENTS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless rows [a.re, a.im, b.re, b.im].
 */
export function coefficients(x: number, m: number[][]): number[][] {
  return call(() => {
    const { a, b } = engine().f64.coefficients(x, index(m));
    return rows(a, b);
  });
}
/**
 * Internal field coefficients in increasing order from n = 1.
 * @customfunction INTERNAL_COEFFICIENTS
 * @param x Dimensionless size parameter, finite in [2^-20, 1e4].
 * @param m Dimensionless index row [re, im], finite nonnegative parts, modulus in (0, 1000].
 * @returns Dimensionless rows [c.re, c.im, d.re, d.im].
 */
export function internal_coefficients(x: number, m: number[][]): number[][] {
  return call(() => {
    const { c, d } = engine().f64.internalCoefficients(x, index(m));
    return rows(c, d);
  });
}
