import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdtempSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { createHash } from "node:crypto";
import { test } from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('step "Ada: build with warnings as errors"');
const end = gate.indexOf('step "Ada: gate regression tests"', start);
assert.ok(start > 0 && end > start);
const block = "set -eu\nstep() { :; }\n" + gate.slice(start, end);
mkdirSync("target/ada", { recursive: true });

function run(tools = {}, before = "") {
  const bin = mkdtempSync(resolve("target/ada/gate-test-"));
  for (const [tool, body] of Object.entries(tools)) {
    writeFileSync(join(bin, tool), "#!/bin/bash\n" + body + "\n", {
      mode: 0o755,
    });
  }
  return spawnSync("/bin/bash", ["-c", before + block], {
    env: { PATH: bin },
    encoding: "utf8",
    timeout: 5000,
  });
}

test("Given no gprbuild when Ada gate runs then all five steps skip", () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"), [
    "SKIPPED: gprbuild",
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: AUnit",
  ]);
});

test("Given a compiler failure when Ada gate runs then the gate fails", () => {
  const result = run(
    { gprbuild: "exit 7", nice: 'exec "$@"' },
    'nice() { shift 2; "$@"; }\n',
  );
  assert.equal(result.status, 7, result.stderr);
});

test("Given gprbuild without optional tools when Ada runs then only those steps skip", () => {
  const result = run(
    { gprbuild: "exit 0", gprls: "exit 1" },
    'nice() { shift 2; "$@"; }\n',
  );
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n"), [
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: AUnit",
  ]);
});

function snapshot(dir) {
  const entries = readdirSync(dir, { withFileTypes: true }).sort((a, b) =>
    a.name.localeCompare(b.name),
  );
  return entries.map((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory()
      ? snapshot(path)
      : [path, createHash("sha256").update(readFileSync(path)).digest("hex")];
  });
}

test("Given installed Ada tools when the Ada gate runs then ada stays clean", (context) => {
  const available = spawnSync("gprbuild", ["--version"], { encoding: "utf8" });
  if (available.error?.code === "ENOENT")
    return context.skip("gprbuild is absent");
  const before = snapshot("ada");
  const result = spawnSync("/bin/bash", ["-c", block], {
    encoding: "utf8",
    timeout: 55000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(snapshot("ada"), before);
});

test("Given crate metadata when versions are read then Ada matches Rust", () => {
  const version = readFileSync("Cargo.toml", "utf8").match(
    /^version = "([^"]+)"/m,
  )[1];
  assert.equal(
    readFileSync("ada/alire.toml", "utf8").match(/^version = "([^"]+)"/m)[1],
    version,
  );
  assert.equal(
    readFileSync("ada/src/ricemath_quad.ads", "utf8").match(
      /Version\s+: constant String := "([^"]+)"/,
    )[1],
    version,
  );
});

test("Given IEEE edge cases when Ada displays errors then Rust text agrees", (context) => {
  if (spawnSync("gprbuild", ["--version"]).error?.code === "ENOENT")
    return context.skip("gprbuild is absent");
  const dir = resolve("target/ada");
  const source = join(dir, "display_reference.rs");
  writeFileSync(
    source,
    `fn main() {
    for bits in [0_u32, 0x80000000, 1, 7, 0x7f7fffff, 0x00800000, 0x3f800001] {
      println!("s{}", f32::from_bits(bits));
    }
    for bits in [0_u64, 0x8000000000000000, 1, 7, 0x7fefffffffffffff,
                 0x0010000000000000, 0x3ff0000000000001] {
      println!("d{}", f64::from_bits(bits));
    }
    let mut bits = 42_u64;
    for _ in 0..128 {
      bits ^= bits << 13; bits ^= bits >> 7; bits ^= bits << 17;
      let d = f64::from_bits(bits); let s = f32::from_bits(bits as u32);
      if d.is_finite() { println!("d{}", d); }
      if s.is_finite() { println!("s{}", s); }
    }
  }`,
  );
  const compile = spawnSync(
    "rustc",
    [source, "-o", join(dir, "display_reference")],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(compile.status, 0, compile.stderr);
  const reference = spawnSync(join(dir, "display_reference"), [], {
    encoding: "utf8",
  });
  assert.equal(reference.status, 0, reference.stderr);
  const actual = spawnSync(join(dir, "display_probe"), [], {
    input: reference.stdout,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.equal(actual.status, 0, actual.stderr);
  const expected = reference.stdout
    .trimEnd()
    .split("\n")
    .map((line) => "the integrand returned inf at x = " + line.slice(1));
  assert.deepEqual(actual.stdout.trimEnd().split("\n"), expected);
});
