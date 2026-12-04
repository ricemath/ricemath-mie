import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, MieError, STATUS } from "../../wasm/js/mie.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { terms, work_len, coefficients, internal_coefficients } from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*set/i);
});
const path = process.env.RICEMATH_MIE_WASM;
assert.ok(path, "RICEMATH_MIE_WASM must name the wasm module");
const mie = await load(await readFile(path));
setEngine(mie);

await test("four functions preserve wrapper f64 bits", (): void => {
  for (const x of [2 ** -20, 2, 100]) {
    const m = [[1.5, 0.01]];
    assert.equal(terms(x), mie.f64.terms(x));
    assert.equal(work_len(x), mie.f64.workLen(x));
    const ab = mie.f64.coefficients(x, { re: 1.5, im: 0.01 });
    const cd = mie.f64.internalCoefficients(x, { re: 1.5, im: 0.01 });
    assert.deepEqual(
      coefficients(x, m),
      ab.a.map((z, i): number[] => {
        const b = ab.b[i];
        assert.ok(b);
        return [z.re, z.im, b.re, b.im];
      }),
    );
    assert.deepEqual(
      internal_coefficients(x, m),
      cd.c.map((z, i): number[] => {
        const d = cd.d[i];
        assert.ok(d);
        return [z.re, z.im, d.re, d.im];
      }),
    );
  }
});
await test("input errors name the input and other exceptions pass through", (): void => {
  assert.throws((): number => terms(-1), /#NUM!.*x/);
  assert.throws((): number[][] => coefficients(2, [[1, -1]]), /#NUM!.*m/);
  assert.throws((): number[][] => coefficients(2, [[]]), /#NUM!.*m/);
  const original = new Error("original");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (e: unknown): boolean => e === original,
  );
  assert.throws(
    (): never =>
      call((): never => {
        throw new MieError(STATUS.NO_VALUE, "no_value", "x", "undefined");
      }),
    /#NUM!.*x/,
  );
  setErrorFactory((code, message): Error => new Error(`${code} ${message}`));
  assert.throws(
    (): never =>
      call((): never => {
        throw new MieError(STATUS.BAD_CALL, "bad_call");
      }),
    /#VALUE!/,
  );
});

await test("invalid sizes and malformed index ranges map to Excel errors", (): void => {
  for (const x of [NaN, Infinity, 0, 2 ** -21, 10001]) {
    assert.throws((): number => work_len(x), /#NUM!.*x/);
    assert.throws((): number[][] => internal_coefficients(x, [[1.5, 0]]), /#NUM!.*x/);
  }
  for (const m of [
    [],
    [[1]],
    [[1, 0, 0]],
    [
      [1, 0],
      [1, 0],
    ],
    [[NaN, 0]],
  ]) {
    assert.throws((): number[][] => internal_coefficients(2, m), /#NUM!.*m/);
  }
});
