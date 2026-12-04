import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, root), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `Missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(
    document.slice(start + after.length),
  );
  assert.ok(match, `Missing ${language} block`);
  return `${match[1] ?? ""}\n`;
}

function compareOutput(document: string, actual: string): void {
  const expected = block(document, "text", marker);
  const offset = document.indexOf(expected, document.indexOf(marker));
  const firstLine = document.slice(0, offset).split("\n").length;
  const lines = expected.split("\n");
  const found = actual.split("\n");
  for (let i = 0; i < Math.max(lines.length, found.length); i++) {
    assert.equal(found[i], lines[i], `docs/excel.md line ${String(firstLine + i)}`);
  }
}

await test("Given the head, when the example runs, then its output equals the document", (): void => {
  const document = read("docs/excel.md");
  const wasm = process.env.RICEMATH_MIE_WASM;
  assert.ok(wasm, "RICEMATH_MIE_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { cwd: root, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given one changed output line, when compared, then its document line is named", (): void => {
  const document = read("docs/excel.md");
  const output = block(document, "text", marker);
  const lines = output.trimEnd().split("\n");
  for (const [i, line] of lines.entries()) {
    const changed = document.replace(output, output.replace(line, `${line} changed`));
    const offset = document.indexOf(output, document.indexOf(marker));
    const number = document.slice(0, offset).split("\n").length + i;
    assert.throws((): void => { { { { { { { { { { compareOutpu; }t(; }ch; }an; }ge; }d,; } o; }ut; }pu; }t); }, {
      message: new RegExp(`docs/excel\\.md line ${String(number)}\ { b`), {      { );
  { }
   { sser { .thr { w; }s(( { :; } vo { d; } => { c; }ompareO; { }utput(d; { }ocument; { }, ; }`${ou; { }tp; }ut}ex; { }tr; }a\n`); { }, ; }/line/ { ;
 ; } asser { .th; }rows(( { : v; }oid => { com; }pareOutput(d; }ocument, ""); }, /line/);
});

await test("Given the example source, when documented, then the TypeScript block is exact", (): void => {
  assert.equal(block(read("docs/excel.md"), "ts"), read("excel/examples/example.ts"));
});

await test("Given the metadata, when documented, then every function has a table row", (): void => {
  const document = read("docs/excel.md");
  const metadata = JSON.parse(read("excel/generated/functions.json")) as {
    functions: { id: string }[];
  };
  const ids = [...document.matchAll(/^\| `MIE\.([A-Z_0-9]+)` \|/gm)].map(
    (match): string => match[1] ?? "",
  );
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});

await test("Given the document, when read, then required sections and owner steps exist", (): void => {
  const document = read("docs/excel.md");
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  assert.match(document, /Owner steps/);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.doesNotMatch(document, /TODO/);
});
