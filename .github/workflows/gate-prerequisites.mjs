import assert from "node:assert/strict";
import {
  mkdtempSync,
  mkdirSync,
  writeFileSync,
  readFileSync,
  rmSync,
  symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const gate = readFileSync(
  new URL("../../tools/gate.sh", import.meta.url),
  "utf8",
);
const tools =
  "aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint maturin node perl perlcritic perltidy prove python3 qemu-aarch64 ruff rustup staticcheck tsc eslint prettier".split(
    " ",
  );
const targets = [
  "aarch64-unknown-linux-gnu",
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
];
function runGate({ missing, target, rustupFails, fault } = {}) {
  const root = mkdtempSync(join(tmpdir(), "quad-gate-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    mkdirSync(join(root, "include"));
    if (fault !== "header") writeFileSync(join(root, "include/Python.h"), "");
    mkdirSync(join(root, "sysroot"));
    for (const pkg of ["@types/node", "typescript-eslint"]) {
      if (fault !== pkg)
        mkdirSync(join(root, "js/node_modules", pkg), { recursive: true });
    }
    for (const name of tools) {
      if (name === missing) continue;
      let body = "exit 0";
      if (name === "cargo")
        body = `if [[ "$1" = fmt || "$1" = clippy ]] && [[ "$2" = --version ]]; then
  [[ "$1" != "$FAULT" ]]; exit $?
fi
echo 'unexpected cargo invocation' >&2; exit 73`;
      if (name === "rustup")
        body = rustupFails
          ? "exit 9"
          : `printf '%s\n' ${targets.filter((t) => t !== target).join(" ")}`;
      if (name === "python3")
        body = `[[ "$*" != *"import pytest"* || "$FAULT" != pytest ]] || exit 1
[[ "$*" != *sysconfig* ]] || echo "$HOME/include"`;
      if (name === "perl") body = `[[ "$*" != *"$FAULT"* || -z "$FAULT" ]]`;
      writeFileSync(join(bin, name), "#!/bin/bash\n" + body + "\n", {
        mode: 0o755,
      });
    }
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    const script = gate.replaceAll(
      "/usr/aarch64-linux-gnu",
      join(root, fault === "sysroot" ? "absent" : "sysroot"),
    );
    writeFileSync(join(root, "tools/gate.sh"), script);
    return spawnSync("/bin/bash", [join(root, "tools/gate.sh")], {
      env: {
        HOME: root,
        PATH: bin,
        FAULT: fault || "",
        RICEMATH_JS_TOOLS: join(root, "js"),
      },
      encoding: "utf8",
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
function rejected(result, message) {
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}
for (const missing of tools)
  test(`missing tool ${missing} fails before cargo`, () => {
    rejected(runGate({ missing }), `required tool ${missing} is not installed`);
  });
for (const target of targets)
  test(`missing target ${target}`, () => {
    rejected(
      runGate({ target }),
      `required Rust target ${target} is not installed`,
    );
  });
test("rustup failure is explicit", () =>
  rejected(
    runGate({ rustupFails: true }),
    "cannot list installed Rust targets",
  ));
for (const [fault, message] of [
  ["FFI::Platypus", "required Perl module FFI::Platypus is missing"],
  ["Test2::V0", "required Perl module Test2::V0 is missing"],
  ["header", "required Python header Python.h is missing"],
  ["pytest", "required Python module pytest is missing"],
  ["sysroot", "required sysroot"],
  ["fmt", "required Rust component rustfmt is missing"],
  ["clippy", "required Rust component clippy is missing"],
  ["@types/node", "required JavaScript package @types/node is missing"],
  [
    "typescript-eslint",
    "required JavaScript package typescript-eslint is missing",
  ],
])
  test(`missing prerequisite ${fault}`, () =>
    rejected(runGate({ fault }), message));
test("valid prerequisites reach cargo checks", () => {
  const result = runGate();
  assert.equal(result.status, 73, result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

function pins(contents) {
  const root = mkdtempSync(join(tmpdir(), "quad-pins-"));
  try {
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    if (contents !== null)
      writeFileSync(join(root, ".github/workflows/test.yml"), contents);
    const start = gate.indexOf(
      'step "workflow actions are pinned by full commit hash"',
    );
    assert.ok(start >= 0, "gate must check workflow action pins");
    const end = gate.indexOf("\nstep ", start + 1);
    return spawnSync(
      "/bin/bash",
      [
        "-c",
        'set -euo pipefail; step() { :; }; fail() { echo "$*" >&2; exit 1; };\n' +
          gate.slice(start, end < 0 ? undefined : end),
      ],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
      },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
test("unpinned workflow action fails", () =>
  assert.equal(pins("      - uses: actions/checkout@v4\n").status, 1));
test("pinned workflow action passes", () =>
  assert.equal(
    pins(
      "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n",
    ).status,
    0,
  ));
test("no workflow passes", () => assert.equal(pins(null).status, 0));

test("only repository-file skip paths remain", () => {
  const skips = gate.split("\n").filter((line) => line.includes("SKIPPED:"));
  assert.equal(skips.length, 5);
  for (const line of skips)
    assert.match(
      line,
      /no C files|excel\/(?:tools\/addin\.mjs|manifest\.xml)|wasm target is not built/,
    );
  assert.doesNotMatch(gate, /have_go|have\(\)|CGO_ENABLED=0 go test/);
});
test("CI provisions prerequisites and runs the gate directly", () => {
  const workflow = readFileSync(
    new URL("./release-ci.yml", import.meta.url),
    "utf8",
  );
  const job = workflow.slice(
    workflow.indexOf("  gate:"),
    workflow.indexOf("  native:"),
  );
  assert.match(
    job,
    /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/,
  );
  assert.doesNotMatch(job, /tee|gate\.log|tail -n/);
});
