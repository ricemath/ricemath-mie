import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const read = (path: string): string => readFileSync(new URL(path, root), "utf8");
const run = (cwd: string, ...args: string[]): ReturnType<typeof spawnSync> =>
  spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], { cwd, encoding: "utf8" });
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "mie-addin-"));
  cpSync(new URL("excel/", root), join(dir, "excel"), { recursive: true });
  return dir;
}
await test("Given generated metadata, when checked, then all 44 functions agree", (): void => {
  const result = run(root.pathname, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(read("excel/generated/functions.json")) as {
    functions: { id: string; parameters: { dimensionality: string }[] }[];
  };
  assert.equal(metadata.functions.length, 44);
  const register = read("excel/src/register.ts");
  const ids = [...register.matchAll(/^  ([A-Z_0-9]+): functions\./gm)].map((m): string => m[1]!);
  assert.deepEqual(ids.sort(), metadata.functions.map((f): string => f.id).sort());
  assert.equal(
    metadata.functions.find((f): boolean => f.id === "COEFFICIENTS")?.parameters[1]?.dimensionality,
    "matrix",
  );
});
await test("Given changed param text, when checked, then TERMS and the first differing line are named", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/src/functions.ts");
  writeFileSync(
    path,
    readFileSync(path, "utf8").replace("@param x Dimensionless", "@param x Changed"),
  );
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /TERMS.*line/i);
});
await test("Given missing documentation, when generated, then the function is named", (): void => {
  for (const text of ["@param x", "@customfunction TERMS"]) {
    const dir = sandbox();
    const path = join(dir, "excel/src/functions.ts");
    const source = readFileSync(path, "utf8");
    writeFileSync(
      path,
      text === "@param x"
        ? source.replace(/@param x .*/, text)
        : source.replace("Number of Mie series terms.", ""),
    );
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /TERMS/);
  }
});
await test("Given valid or broken manifest resources, when checked, then only the valid manifest passes", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/manifest.xml");
  const source = readFileSync(path, "utf8");
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const broken of [
    source.replace('DefaultValue="MIE"', 'DefaultValue="WRONG"'),
    source.replace("excel/src/functions.html", "missing.html"),
    source.replace("</OfficeApp>", "</Wrong>"),
    source.replace("0.1.0.0", "0.2.0.0"),
  ]) {
    writeFileSync(path, broken);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
