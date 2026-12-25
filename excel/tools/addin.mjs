import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { spawnSync } from "node:child_process";
const root = resolve(import.meta.dirname, "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const files = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.ts",
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function shape(type) {
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type)) fail(`Unsupported type: ${type}`);
  return {
    type: type.replace("[][]", ""),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const block of source.matchAll(/\/\*\*([\s\S]*?)\*\//g)) {
      const doc = block[1]
        .split("\n")
        .map((line) => line.replace(/^\s*\* ?/, "").trim())
        .join("\n")
        .trim();
      if (!doc.includes("@customfunction")) continue;
      const signature = source
        .slice(block.index + block[0].length)
        .match(/^\s*export function (\w+)\(([^)]*)\): ([\w\[\]]+)\s*\{/);
      if (!signature) fail(`${file}: unsupported custom function signature`);
      const [, name, args, result] = signature;
      const id = doc.match(/@customfunction\s+(\w+)/)?.[1];
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!id || !description) fail(`${id ?? name}: missing description or id`);
      const parameters = args.trim()
        ? args
            .split(",")
            .filter((arg) => arg.trim())
            .map((arg) => {
              const [parameter, type] = arg.trim().split(/\s*:\s*/);
              const parameterDoc = doc.match(new RegExp(`@param ${parameter}[^\\S\\n]+([^\\n]+)`));
              const text = parameterDoc?.[1]?.trim();
              if (!text || text.startsWith("@")) fail(`${id}: missing @param ${parameter} text`);
              return { name: parameter, description: text, ...shape(type) };
            })
        : [];
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = resolve(root, "excel/generated/functions.json");
  if (!check) {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, expected);
    return;
  }
  const actual = existsSync(path) ? readFileSync(path, "utf8") : "";
  if (actual === expected) return;
  const lines = expected.split("\n");
  const difference = lines.findIndex((value, i) => value !== actual.split("\n")[i]);
  const line = difference < 0 ? lines.length : difference;
  const preceding = lines.slice(0, line + 1).join("\n");
  const id = preceding.match(/"id": "([^"]+)"/g)?.at(-1) ?? "functions.json";
  fail(`${id}: functions.json differs at line ${line + 1}`);
}
// Strict XML subset used by this manifest; reject unsupported declarations and entities.
function xml(text) {
  const stack = [];
  const nodes = [];
  let roots = 0;
  const tokens = text.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== text) fail("Malformed XML delimiter");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?xml ")) continue;
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const close = token.match(/^<\/([\w:.-]+)\s*>$/);
    if (close) {
      if (stack.pop() !== close[1]) fail("Malformed XML closing tag");
      continue;
    }
    const tag = token.match(
      /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<&]*"|'[^'<&]*'))*)\s*(\/?)>$/,
    );
    if (!tag) fail("Malformed XML tag");
    if (!stack.length && ++roots > 1) fail("Multiple XML roots");
    const attrs = {};
    for (const attr of tag[2].matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)) {
      if (attr[1] in attrs) fail("Duplicate XML attribute");
      attrs[attr[1]] = attr[3];
    }
    nodes.push({ name: tag[1], attrs });
    if (!tag[3]) stack.push(tag[1]);
  }
  if (stack.length || roots !== 1) fail("Unclosed XML");
  return nodes;
}
function checkManifest() {
  const text = read("excel/manifest.xml");
  const nodes = xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(text))
    fail("Manifest Id must be a GUID");
  if (!text.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Manifest Version mismatch");
  const ns = nodes.find((node) => node.name === "Namespace")?.attrs.resid;
  if (!ns || !nodes.some((node) => node.attrs.id === ns && node.attrs.DefaultValue === "QUAD"))
    fail("Manifest namespace must be QUAD");
  for (const node of nodes) {
    if (node.attrs.resid && !nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource ${node.attrs.resid}`);
    const url = node.attrs.DefaultValue ?? "";
    if (!(node.name === "bt:Url" || (node.name === "SourceLocation" && node.attrs.DefaultValue)))
      continue;
    const parsed = new URL(url);
    const path = parsed.pathname.slice(1);
    if (
      parsed.origin !== "https://localhost:3000" ||
      !files[path] ||
      !existsSync(resolve(root, files[path]))
    )
      fail(`Missing build resource: ${url}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(out ?? fail("build requires an output directory"));
  const args = ["-p", resolve(root, "excel/tsconfig.json"), "--noEmit", "false"];
  args.push("--rootDir", root, "--outDir", dest);
  const result = spawnSync("tsc", args, { stdio: "inherit" });
  if (result.error || result.status !== 0) fail("tsc failed");
  const copy = (source, target = source) => {
    mkdirSync(dirname(resolve(dest, target)), { recursive: true });
    copyFileSync(resolve(root, source), resolve(dest, target));
  };
  for (const path of [
    "wasm/js/quad.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path);
  const wasm = "target/wasm/ricemath_quad_wasm.wasm";
  if (existsSync(resolve(root, wasm))) copy(wasm, "excel/src/ricemath_quad_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built; add-in module copy");
  for (const path of Object.keys(files))
    if (!existsSync(resolve(dest, path))) fail(`Missing built resource: ${path}`);
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(arg);
  else fail("Expected functions-json [--check], check-manifest, or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
