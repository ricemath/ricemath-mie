import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((part): number => {
    assert.match(part, /^[a-f0-9]{16}$/i);
    view.setBigUint64(0, BigInt(`0x${part}`), true);
    return view.getFloat64(0, true);
  });
}
export function bits(values: number[]): string {
  return values
    .map((value): string => {
      view.setFloat64(0, value, true);
      return view.getBigUint64(0, true).toString(16).padStart(16, "0");
    })
    .join(",");
}
export interface ResultRow {
  name: string;
  at: string;
  args: number[];
  selection: string;
  code: number;
  expected: string;
  detail: string;
}
export function results(text: string): ResultRow[] {
  const rows: ResultRow[] = [];
  let total = 0;
  let end: number | undefined;
  for (const line of text.trimEnd().split("\n")) {
    assert.equal(end, undefined, "row after END");
    if (line.startsWith("END ")) {
      end = Number(line.slice(4));
      continue;
    }
    const c = line.split("\t");
    assert.equal(c.length, 9);
    const [tag, precision, name, at, args, selection, code, expected, detail] = c;
    assert.equal(tag, "R");
    assert.ok(precision === "f64" || precision === "f32");
    total++;
    if (precision !== "f64") continue;
    assert.ok(name && at && args && selection && code && expected && detail);
    rows.push({ name, at, args: numbers(args), selection, code: Number(code), expected, detail });
  }
  assert.equal(total, end, "R count must match END");
  return rows;
}
export function fixtures(): Map<string, string[][]> {
  const tables = new Map<string, string[][]>();
  for (const dir of ["fixtures", "data"]) {
    const root = new URL(`../../../tests/${dir}/`, import.meta.url);
    for (const file of readdirSync(root).filter(
      (name): boolean => name.endsWith(".tsv") && name !== "uncertain_reference.tsv",
    )) {
      tables.set(
        file,
        readFileSync(new URL(file, root), "utf8")
          .trimEnd()
          .split("\n")
          .filter((line): boolean => line.length > 0 && !line.startsWith("#"))
          .map((line): string[] => line.split("\t")),
      );
    }
  }
  return tables;
}
