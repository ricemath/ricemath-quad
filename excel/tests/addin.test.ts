import assert from "node:assert/strict";
import { cpSync, existsSync, mkdtempSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "quad-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
  });
}
function change(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
}

await test("Given JSDoc, when a param changes, then --check names its function", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  change(dir, "src/functions.ts", "@param y Sample values", "@param y Altered samples");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /TRAPEZOID.*line/);
});

await test("Given incomplete JSDoc, when generated, then the function is named", (): void => {
  for (const text of [
    "Integrate evenly spaced samples with the trapezoid rule.",
    "Sample values on a uniform grid, in sample units; at least one finite value.",
  ]) {
    const dir = sandbox();
    change(dir, "src/functions.ts", text, "");
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /TRAPEZOID/);
  }
});

await test("Given invalid manifests, when validated, then they fail", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  const missing = sandbox();
  unlinkSync(join(missing, "excel/src/functions.html"));
  assert.notEqual(run(missing, "check-manifest").status, 0);
  for (const [from, to] of [
    [
      'id="Functions.Namespace" DefaultValue="QUAD"',
      'id="Functions.Namespace" DefaultValue="OTHER"',
    ],
    ["excel/src/register.js", "missing.js"],
    ["</Hosts>", "</Hostz>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    const dir = sandbox();
    assert.ok(from !== undefined && to !== undefined);
    change(dir, "manifest.xml", from, to);
    assert.notEqual(run(dir, "check-manifest").status, 0, from);
  }
});

await test(
  "Given metadata, when registered, then the map covers every function",
  async (): Promise<void> => {
    const ids: string[] = [];
    let ready: (() => Promise<void>) | undefined;
    Object.assign(globalThis, {
      Office: {
        onReady: (callback: () => Promise<void>): void => {
          ready = callback;
        },
      },
      CustomFunctions: {
        associate: (id: string): void => {
          ids.push(id);
        },
        Error: class extends Error {},
        ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
      },
    });
    const { registrations } = await import("../src/register.ts");
    const metadata = JSON.parse(
      readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
    ) as {
      functions: { id: string; result: { dimensionality: string } }[];
    };
    assert.deepEqual(
      Object.keys(registrations).sort(),
      metadata.functions.map((fn) => fn.id).sort(),
    );
    assert.equal(metadata.functions.length, 5);
    assert.ok(ready);
    globalThis.fetch = (): Promise<Response> => Promise.resolve(new Response("", { status: 503 }));
    await assert.rejects(ready(), /module fetch failed: 503/);
    assert.deepEqual(ids, []);
    const wasm = join(root, "target/wasm/ricemath_quad_wasm.wasm");
    if (existsSync(wasm)) {
      globalThis.fetch = (): Promise<Response> =>
        Promise.resolve(new Response(new Uint8Array(readFileSync(wasm)).buffer));
      await ready();
      assert.deepEqual(ids.sort(), Object.keys(registrations).sort());
      assert.equal(registrations.TRAPEZOID([[0, 1, 2]], 1), 2);
      assert.throws(() => registrations.TRAPEZOID([], 1), /#NUM!/);
    }
    assert.equal(
      metadata.functions.find((fn) => fn.id === "DEFAULTS")?.result.dimensionality,
      "matrix",
    );
  },
);

await test("Given the sources, when built, then manifest resources and wrapper exist", (): void => {
  const out = mkdtempSync(join(tmpdir(), "quad-build-"));
  const result = run(root, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/quad.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(out, file)).length > 0, file);
  }
  if (existsSync(join(root, "target/wasm/ricemath_quad_wasm.wasm"))) {
    assert.deepEqual(
      readFileSync(join(out, "excel/src/ricemath_quad_wasm.wasm")),
      readFileSync(join(root, "target/wasm/ricemath_quad_wasm.wasm")),
    );
  }
  assert.match(
    readFileSync(join(out, "excel/src/register.js"), "utf8"),
    /\.\.\/\.\.\/wasm\/js\/quad.js/,
  );
});
