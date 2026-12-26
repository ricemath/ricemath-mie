import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/mie.js";
import { setEngine } from "../src/engine.ts";
import * as mie from "../src/functions.ts";

const root = new URL("../../", import.meta.url);
const document = readFileSync(new URL("docs/excel.md", root), "utf8");
const wasm = process.env.RICEMATH_MIE_WASM;
assert.ok(wasm, "RICEMATH_MIE_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));

type Cell = number | number[][];
type Fn = (...args: Cell[]) => Cell;
const functions = mie as unknown as Record<string, Fn>;

function argument(text: string): Cell {
  if (!text.startsWith("{")) return Number(text);
  return text
    .slice(1, -1)
    .split(";")
    .map((row): number[] => row.split(",").map(Number));
}

function split(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const ch = text.charAt(i);
    if (ch === "{") depth += 1;
    if (ch === "}") depth -= 1;
    if (ch === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts;
}

function show(value: Cell): string {
  if (typeof value === "number") return value.toPrecision(12);
  const rows = value
    .slice(0, 3)
    .map((row): string => row.map((v): string => v.toPrecision(12)).join(" | "));
  if (value.length > 3) rows.push(`... ${String(value.length)} rows`);
  return rows.join("\n");
}

function evaluate(formula: string): string {
  const match = /^=MIE\.([A-Z_0-9]+)\((.*)\)$/.exec(formula);
  assert.ok(match, `Not a formula: ${formula}`);
  const fn = functions[(match[1] ?? "").toLowerCase()];
  assert.ok(fn, `Unknown function in ${formula}`);
  try {
    return show(fn(...split(match[2] ?? "").map(argument)));
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}

const pairs = [
  ...document.matchAll(/```excel\n([^`]*?)\n```\n\nCell shows:\n\n```text\n([^`]*?)\n```/g),
];

await test("Given the page, when read, then every function has an example", (): void => {
  // The _U functions are replayed against the reference table in uncertain.test.ts.
  const ids = [...document.matchAll(/^\| `MIE\.([A-Z_0-9]+)` \|/gm)].filter(
    (match): boolean => !(match[1] ?? "").endsWith("_U"),
  ).length;
  assert.ok(pairs.length >= ids + 2, "each function and the quick start need an example");
});

await test("Given each example formula, when replayed through the binding, then its output equals the page", (): void => {
  for (const [, formula, shown] of pairs) {
    assert.equal(evaluate(formula ?? ""), shown, `docs/excel.md example ${formula ?? ""}`);
  }
});

await test("Given a changed result, when compared, then the replay differs", (): void => {
  const [, formula, shown] = pairs[0] ?? [];
  assert.notEqual(evaluate(formula ?? ""), `${shown ?? ""}1`);
});
