/** Shared conversions for the generated numeric forms. */
import { MieError, STATUS } from "./mie.js";

/** @typedef {import('./number-forms.js').Ratio} Ratio */
/** @param {string} reason */
function refuse(reason) {
  return new MieError(STATUS.INVALID_INPUT, "invalid_input", "number", reason);
}

/** @param {unknown} value @returns {bigint} */
function integer(value) {
  if (typeof value !== "bigint" || value < -(1n << 63n) || value >= (1n << 63n)) {
    throw refuse("expected a signed 64-bit bigint");
  }
  return value;
}

/** Normalize a rational with a positive denominator. @param {Ratio} value @returns {Ratio} */
function normalize({ num, den }) {
  if (den === 0n) throw refuse("denominator must not be zero");
  if (den < 0n) { num = -num; den = -den; }
  let a = num < 0n ? -num : num, b = den;
  while (b !== 0n) { const rest = a % b; a = b; b = rest; }
  return { num: num / a, den: den / a };
}

/** @param {unknown} value @returns {Ratio} */
function ratio(value) {
  if (typeof value === "bigint") return { num: integer(value), den: 1n };
  if (typeof value !== "object" || value === null || !("num" in value) || !("den" in value)) {
    throw refuse("expected a bigint or { num, den } with bigint parts");
  }
  return normalize({ num: integer(value.num), den: integer(value.den) });
}

/** Round the rational once, to nearest, with ties to even. @param {Ratio} value */
function nearest({ num, den }) {
  const negative = num < 0n;
  if (negative) num = -num;
  if (num === 0n) return 0;
  let exponent = num.toString(2).length - den.toString(2).length;
  if (exponent >= 0 ? num < (den << BigInt(exponent)) : (num << BigInt(-exponent)) < den) exponent--;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? num << BigInt(shift) : num;
  const denominator = shift >= 0 ? den : den << BigInt(-shift);
  let mantissa = numerator / denominator;
  const remainder = numerator % denominator;
  if (2n * remainder > denominator || (2n * remainder === denominator && mantissa % 2n !== 0n)) mantissa++;
  const result = Number(mantissa) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/** @param {unknown} value */
function rounded(value) {
  const fraction = ratio(value);
  const result = nearest(fraction);
  if (fraction.den === 1n && BigInt(result) !== fraction.num) {
    throw refuse("integer cannot be represented exactly as a number");
  }
  return result;
}

/** @param {string} operation @param {Ratio} a @param {Ratio} b @returns {Ratio} */
export function fractionOp(operation, a, b) {
  if (operation === "mul") return normalize({ num: a.num * b.num, den: a.den * b.den });
  if (operation === "div") return normalize({ num: a.num * b.den, den: a.den * b.num });
  return normalize({ num: a.num * b.den + (operation === "sub" ? -b.num : b.num) * a.den, den: a.den * b.den });
}

/**
 * Build one generated form using the current plain bindings.
 * @param {string} name @param {string[]} kinds @param {string} form
 * @param {Function} plain @param {Function} single
 * @param {((values: Ratio[]) => Ratio) | undefined} exact
 */
export function makeForm(name, kinds, form, plain, single, exact) {
  /** @param {...any} values */
  return (...values) => {
    if (values.length !== kinds.length) throw refuse(`${name}: wrong argument count`);
    const convert = form === "F32" ? (/** @type {unknown} */ value) => {
      if (typeof value !== "number" || !Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
        throw refuse("expected a finite number in the f32 range");
      }
      return Math.fround(value);
    } : exact ? ratio : rounded;
    const args = values.map((value, i) => {
      if (kinds[i] === "a") {
        if (!Array.isArray(value)) throw refuse("expected an array");
        return value.map(convert);
      }
      if (kinds[i] === "c") {
        if (value !== null && typeof value === "object" && "re" in value && "im" in value) {
          return { re: convert(value.re), im: convert(value.im) };
        }
        return { re: convert(value), im: convert(form === "F32" ? 0 : 0n) };
      }
      return convert(value);
    });
    if (exact) {
      const fractions = /** @type {Ratio[]} */ (args);
      if (fractions.some((v) => v.num <= 0n)) throw refuse(`${name}: inputs must be positive`);
      return exact(fractions);
    }
    return (form === "F32" ? single : plain)(...args);
  };
}
