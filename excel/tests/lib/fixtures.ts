import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

/** Read generated TSV rows, skipping comments. */
export function fixtures(name: string): Record<string, string>[] {
  const lines = readFileSync(new URL(`../../../tests/fixtures/${name}`, import.meta.url), "utf8")
    .split(/\r?\n/)
    .filter((line) => line !== "" && !line.startsWith("#"));
  const columns = lines.shift()?.split("\t");
  assert.ok(columns, `${name}: missing header`);
  return lines.map((line) => {
    const fields = line.split("\t");
    assert.equal(fields.length, columns.length, `${name}: field count`);
    return Object.fromEntries(columns.map((column, index) => [column, fields[index] ?? ""]));
  });
}

/** A missing optional value is never passed to BigInt. */
export function fromBits(field: string): number | undefined {
  if (field === "-") return undefined;
  assert.match(field, /^[0-9a-f]{16}$/i);
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${field}`));
  return view.getFloat64(0);
}

export function requiredNumber(field: string): number {
  const value = fromBits(field);
  assert.notEqual(value, undefined, "required f64 field is absent");
  return value as number;
}

export function bitList(field: string): number[] {
  return field === "-" ? [] : field.split(",").map(requiredNumber);
}

/** Read the Rust producer's C (cases), S (samples), Q (sequences) records. */
export function results(path: string): string[][] {
  const lines = readFileSync(path, "utf8")
    .trim()
    .split(/\r?\n/)
    .map((line) => line.split("\t"));
  const records = lines.filter(([tag]) => tag === "C" || tag === "S" || tag === "Q");
  assert.ok(records.length > 0, "results contain no C/S/Q records");
  assert.equal(Number(lines.at(-1)?.[1]), records.length, "END count must include every result");
  assert.equal(lines.at(-1)?.[0], "END", "results must be complete");
  return records.filter((fields) => fields[1] === "f64");
}
