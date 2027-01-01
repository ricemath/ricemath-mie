import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: "number",
  dimensionality: type === "number[][]" ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\): (number(?:\[\]\[\])?)/g,
    )) {
      const [, block, , args, result] = match;
      const doc = block
        .split("\n")
        .map((s) => s.replace(/^\s*\* ?/, "").trim())
        .join("\n")
        .trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = args
        .split(",")
        .filter((a) => a.trim())
        .map((arg) => {
          const [param, type] = arg.trim().split(/:\s*/);
          const text = new RegExp(`@param ${param}[^\\S\\n]+([^\\n]+)`).exec(doc)?.[1]?.trim();
          if (!text) fail(`${id}: @param ${param} missing text`);
          if (!/^number(?:\[\]\[\])?$/.test(type)) fail(`${id}: unsupported type ${type}`);
          return { name: param, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = resolve(root, "excel/generated/functions.json");
  if (check) {
    const actual = existsSync(path) ? readFileSync(path, "utf8") : "";
    const a = actual.split("\n"),
      b = expected.split("\n");
    const line = b.findIndex((text, i) => text !== a[i]);
    if (actual !== expected) {
      const index = line < 0 ? b.length : line;
      const id =
        [
          ...b
            .slice(0, index + 1)
            .join("\n")
            .matchAll(/"id": "([^"]+)"/g),
        ].at(-1)?.[1] ?? "metadata";
      fail(`${id}: functions.json differs at line ${index + 1}: expected ${b[index] ?? "EOF"}`);
    }
  } else {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, expected);
  }
}
// A deliberately restricted XML reader: no DTD, entities beyond XML built-ins, or mixed markup.
function xml(text) {
  const stack = [],
    nodes = [];
  let roots = 0;
  const clean = text.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?xml[^?]*\?>/, "");
  const tokens = clean.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== clean) fail("Malformed XML markup");
  for (const token of tokens) {
    if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token))
      fail("Malformed XML entity");
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("XML text outside root");
      continue;
    }
    const close = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (close) {
      if (stack.pop() !== close[1]) fail("Malformed XML closing tag");
      continue;
    }
    const open = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*\/?>$/.exec(token);
    if (!open) fail("Malformed XML tag");
    const pairs = [...open[2].matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)].map((m) => [m[1], m[3]]);
    const attrs = Object.fromEntries(pairs);
    if (pairs.length !== Object.keys(attrs).length) fail("Duplicate XML attribute");
    if (!stack.length && ++roots !== 1) fail("Multiple XML roots");
    nodes.push({ name: open[1], attrs });
    if (!token.endsWith("/>")) stack.push(open[1]);
  }
  if (stack.length || roots !== 1) fail("Incomplete XML");
  return nodes;
}
const assets = [
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/mie.js",
  // The wrapper imports the generated forms and their shared conversions.
  "wasm/js/number-forms.js",
  "wasm/js/number-support.js",
];
function manifest() {
  const text = read("excel/manifest.xml");
  const nodes = xml(text);
  if (!/<Id>[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}<\/Id>/i.test(text))
    fail("Invalid manifest GUID");
  if (!text.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Manifest version mismatch");
  const ref = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  const namespace = nodes.find((n) => n.attrs.id === ref)?.attrs.DefaultValue;
  if (namespace !== "MIE") fail("Manifest namespace must be MIE");
  for (const { name, attrs } of nodes) {
    if ((name === "bt:Url" || name === "SourceLocation") && attrs.DefaultValue) {
      const url = new URL(attrs.DefaultValue);
      if (url.origin !== "https://localhost:3000" || url.search || url.hash)
        fail("Invalid resource URL");
      const path = url.pathname.slice(1);
      const source =
        path.endsWith(".js") && path.startsWith("excel/src/") ? path.replace(/\.js$/, ".ts") : path;
      if (!(assets.includes(path) || source !== path) || !existsSync(resolve(root, source)))
        fail(`Missing manifest resource: ${path}`);
    }
    if (attrs.resid && !nodes.some((n) => n.attrs.id === attrs.resid))
      fail(`Missing manifest resource id: ${attrs.resid}`);
  }
}
function build(out) {
  manifest();
  functionsJson(true);
  const dest = resolve(out);
  execFileSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  for (const path of assets) {
    mkdirSync(dirname(resolve(dest, path)), { recursive: true });
    copyFileSync(resolve(root, path), resolve(dest, path));
  }
  // NodeNext uses the package's module marker; include it for serving and local smoke tests.
  copyFileSync(resolve(root, "excel/package.json"), resolve(dest, "excel/package.json"));
  const wasm = resolve(root, "target/wasm/ricemath_mie_wasm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, resolve(dest, "excel/src/ricemath_mie_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built");
  console.log(`Built ${relative(root, dest)}`);
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Too many arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) manifest();
  else if (command === "build" && arg) build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
