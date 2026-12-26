import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const sourceUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
const sourceMarker = "<!-- source of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `missing ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(document.slice(start));
  assert.ok(match?.[1], `missing ${language} block`);
  return match[1];
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text", marker).split("\n");
  const actual = output.split("\n");
  const start = document.indexOf(block(document, "text", marker));
  const firstLine = document.slice(0, start).split("\n").length;
  for (let index = 0; index < Math.max(expected.length, actual.length); index++) {
    assert.equal(actual[index], expected[index], `docs/excel.md line ${String(firstLine + index)}`);
  }
}

function exampleOutput(): string {
  const wasm = process.env.RICEMATH_QUAD_WASM;
  assert.ok(wasm, "RICEMATH_QUAD_WASM must name the module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(sourceUrl), wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

await test("Given the module, when the example runs, then the document output agrees", (): void => {
  compareOutput(readFileSync(documentUrl, "utf8"), exampleOutput());
});

await test("Given changed output, when compared, then the document line is named", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const output = exampleOutput();
  const first = block(document, "text", marker).split("\n")[0];
  assert.ok(first);
  const changed = document.replace(first, `${first} changed`);
  const line = document.slice(0, document.indexOf(first)).split("\n").length;
  assert.throws(
    (): void => {
      compareOutput(changed, output);
    },
    new RegExp(`docs/excel.md line ${String(line)}`),
  );
});

await test("Given the source, when documented, then the ts block is identical", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts", sourceMarker),
    readFileSync(sourceUrl, "utf8"),
  );
});

await test("Given metadata, when documented, then every ID and section appears", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) assert.ok(document.includes(`QUAD.${id}`), id);
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  assert.match(document, /Do these steps by hand/);
  assert.ok(!document.includes("TO" + "DO"));
});

await test("Given function examples, when read, then each is a real output line", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const real = new Set(exampleOutput().split("\n"));
  const lines = [...document.matchAll(/- \*\*Example:\*\*\n\n```text\n([\s\S]*?)```/g)].flatMap(
    (m): string[] => (m[1] ?? "").trim().split("\n"),
  );
  assert.ok(lines.length >= 5);
  for (const line of lines) assert.ok(real.has(line), `example not in real output: ${line}`);
});
