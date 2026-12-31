// Assistant acceptance checks run after the gate builds the Python C library.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const root = fileURLToPath(new URL("../", import.meta.url));
const env = {
  ...process.env,
  PYTHONPATH: `${root}python`,
  PYTHONDONTWRITEBYTECODE: "1",
  RICEMATH_MIE_LIB: `${root}target/release/libricemath_mie_capi.so`,
};

function python(args) {
  const result = spawnSync("python3", args, {
    cwd: root,
    env,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

test("a missing entry, wrong example and unfindable question are rejected", () => {
  python(["tools/check_assistant.py", "pyrmathmie", "--self-test"]);
});

test("every example matches and each question finds its function", () => {
  python(["tools/check_assistant.py", "pyrmathmie"]);
});

test("importlib resource matches the documented catalog", () => {
  python(["python/check_assistant_resource.py", "docs/assistant/functions.json"]);
});
