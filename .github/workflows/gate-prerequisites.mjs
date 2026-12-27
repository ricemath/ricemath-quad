import assert from "node:assert/strict";
import {
  mkdtempSync,
  mkdirSync,
  writeFileSync,
  readFileSync,
  readdirSync,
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
  "aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran gnat gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild maturin node perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc eslint prettier".split(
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
      if (name === "cobc") body = `echo "cobc (GnuCOBOL) \${COBC_VERSION}"`;
      if (name === "python3")
        body = `[[ "$*" != *"import pytest"* || "$FAULT" != pytest ]] || exit 1
[[ "$*" != *sysconfig* ]] || echo "$HOME/include"`;
      if (name === "perl") body = `[[ "$*" != *"$FAULT"* || -z "$FAULT" ]]`;
      writeFileSync(join(bin, name), "#!/bin/bash\n" + body + "\n", {
        mode: 0o755,
      });
    }
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    symlinkSync("/usr/bin/sed", join(bin, "sed"));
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
        COBC_VERSION: fault === "old cobc" ? "2.2.0" : "3.1.2.0",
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
  ["old cobc", "required tool cobc must be GnuCOBOL 3 or later"],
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
  assert.equal(skips.length, 6);
  for (const line of skips)
    assert.match(
      line,
      /no C files|excel\/(?:tools\/addin\.mjs|manifest\.xml)|wasm target is not built|setuptools or wheel is not installed/,
    );
  assert.doesNotMatch(gate, /have_go|have\(\)|CGO_ENABLED=0 go test/);
});
test("CI provisions prerequisites and runs the gate directly", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  const job = workflow.slice(workflow.indexOf("  gate:"));
  assert.match(
    job,
    /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/,
  );
  assert.doesNotMatch(job, /tee|gate\.log|tail -n/);
});

const citation = readFileSync(
  new URL("../../CITATION.cff", import.meta.url),
  "utf8",
);
function releaseFiles(change = () => {}) {
  const root = mkdtempSync(join(tmpdir(), "quad-release-"));
  try {
    const files = {
      citation,
      zenodo: JSON.parse(
        readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
      ),
    };
    change(files);
    writeFileSync(join(root, "CITATION.cff"), files.citation);
    writeFileSync(join(root, ".zenodo.json"), JSON.stringify(files.zenodo));
    const start = gate.indexOf(
      'step "release files: CITATION.cff and .zenodo.json"',
    );
    assert.ok(start >= 0, "gate must check release files");
    const end = gate.indexOf("\nstep ", start + 1);
    return spawnSync(
      "/bin/bash",
      [
        "-c",
        "set -euo pipefail; step() { :; };\n" +
          gate.slice(start, end < 0 ? undefined : end),
      ],
      { cwd: root, encoding: "utf8", timeout: 5000 },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("Given real release files, when checked, then empty owner fields pass", () => {
  const result = releaseFiles();
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
for (const field of ["doi", "publication_date"])
  test(`Given Zenodo with filled ${field}, when checked, then it fails`, () => {
    assert.equal(
      releaseFiles(({ zenodo }) => {
        zenodo[field] = "filled";
      }).status,
      1,
    );
  });
test("Given a later creator with filled orcid, when checked, then it fails", () => {
  assert.equal(
    releaseFiles(({ zenodo }) => {
      zenodo.creators.push({ name: "Example", orcid: "filled" });
    }).status,
    1,
  );
});
for (const field of ["orcid", "doi", "date-released"])
  for (const value of ['"filled"', "", "null"])
    test(`Given citation ${field}: ${value}, when checked, then it fails`, () => {
      assert.equal(
        releaseFiles((files) => {
          files.citation += `\n${field}: ${value}\n`;
        }).status,
        1,
      );
    });
test("Given explicitly empty citation owner fields, when checked, then they pass", () => {
  assert.equal(
    releaseFiles((files) => {
      files.citation += '\norcid: ""\ndoi: ""\ndate-released: ""\n';
    }).status,
    0,
  );
});
for (const [field, value] of [
  ["title", "different"],
  ["license", "MIT"],
])
  test(`Given wrong Zenodo ${field}, when checked, then it fails`, () => {
    assert.equal(
      releaseFiles(({ zenodo }) => {
        zenodo[field] = value;
      }).status,
      1,
    );
  });
for (const field of ["cff-version", "title", "license"])
  test(`Given citation without ${field}, when checked, then it fails`, () => {
    assert.equal(
      releaseFiles((files) => {
        files.citation = files.citation.replace(
          new RegExp(`^${field}:.*\\n`, "m"),
          "",
        );
      }).status,
      1,
    );
  });

const repository = new URL("../..", import.meta.url).pathname;
function packageStep({ list, code = 0 } = {}) {
  const root = mkdtempSync(join(tmpdir(), "quad-package-"));
  try {
    mkdirSync(join(root, "bin"));
    writeFileSync(join(root, "list.txt"), list ?? "");
    writeFileSync(
      join(root, "bin", "cargo"),
      `#!/bin/sh\ncat "${join(root, "list.txt")}"\nexit ${code}\n`,
      { mode: 0o755 },
    );
    const start = gate.indexOf('step "crates.io package: file list and size"');
    assert.ok(start >= 0, "gate must check the crates.io package");
    const end = gate.indexOf("\nstep ", start + 1);
    return spawnSync(
      "/bin/bash",
      [
        "-c",
        "set -euo pipefail; step() { :; };\n" +
          gate.slice(start, end < 0 ? undefined : end),
      ],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
        env: {
          ...process.env,
          PATH: `${join(root, "bin")}:${process.env.PATH}`,
        },
      },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
function repositoryList() {
  const result = spawnSync(
    "cargo",
    ["package", "--list", "--allow-dirty", "--offline"],
    { cwd: repository, encoding: "utf8", timeout: 30000 },
  );
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

test("Given the package list of this repository, when checked, then it passes", () => {
  const result = packageStep({ list: repositoryList() });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(
    result.stdout,
    /^crates\.io package: \d+ files, archive \d+ bytes$/m,
  );
});
test("Given an extra path tools/gate.sh, when checked, then it fails and names it", () => {
  const result = packageStep({ list: `${repositoryList()}tools/gate.sh\n` });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /path tools\/gate\.sh is not allowed/);
});
test("Given a list without LICENSE-MIT, when checked, then it fails", () => {
  const list = repositoryList().replace(/^LICENSE-MIT\n/m, "");
  const result = packageStep({ list });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required path LICENSE-MIT/);
});
test("Given a cargo that exits 1, when checked, then it fails", () => {
  const result = packageStep({ list: "Cargo.toml\n", code: 1 });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /failed with exit 1/);
});
const releaseWorkflow = readFileSync(
  new URL("./release.yml", import.meta.url),
  "utf8",
);
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:/m,
  );
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.deepEqual(
    [
      ...workflow
        .slice(workflow.indexOf("\njobs:\n"))
        .matchAll(/^  ([\w-]+):$/gm),
    ].map((match) => match[1]),
    ["check", "publish-crate"],
  );
  const check = workflow.slice(
    workflow.indexOf("  check:"),
    workflow.indexOf("  publish-crate:"),
  );
  const publish = workflow.slice(workflow.indexOf("  publish-crate:"));
  assert.match(publish, /needs: check/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  assert.doesNotMatch(check, /tools\/gate\.sh|id-token/);
  assert.match(check, /run: cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(publish, /id: exists/);
  assert.match(
    publish,
    /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v1\.0\.6/,
  );
  assert.equal((workflow.match(/secrets\./g) ?? []).length, 0);
  const publishSteps = publish.split(/^      - /m).slice(1);
  const cargoSteps = publishSteps.filter((step) =>
    /^run: cargo publish --locked$/m.test(step),
  );
  assert.equal(cargoSteps.length, 1);
  assert.match(
    cargoSteps[0],
    /^run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/,
  );
  const uses = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.equal(uses.length, 5);
  for (const line of uses)
    assert.match(line, /uses: [\w/-]+@[0-9a-f]{40} # \S+/);
}

test("Given release.yml, when checked, then it uses trusted publishing with no stored secret", () => {
  checkReleaseWorkflow(releaseWorkflow);
});

for (const location of ["job", "second step", "check job"])
  test(`Given a stored release token in the ${location}, when checked, then it fails`, () => {
    const tokenEnv =
      "        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
    let workflow = releaseWorkflow;
    if (location === "job") {
      workflow = workflow.replace(
        "  publish-crate:\n",
        "  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
      );
    } else if (location === "second step") {
      workflow += "      - run: echo ready\n" + tokenEnv;
    } else {
      workflow = workflow.replace(
        "      - run: cargo package --locked\n",
        "      - run: cargo package --locked\n      - run: nice -n 10 tools/gate.sh\n",
      );
    }
    assert.throws(() => checkReleaseWorkflow(workflow), assert.AssertionError);
  });

test("Given ci.yml, when read, then both events run one pinned gate job", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m,
  );
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.deepEqual(
    [...workflow.slice(workflow.indexOf("\njobs:")).matchAll(/^  (\w+):$/gm)].map((match) => match[1]),
    ["gate"],
  );
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(
    workflow,
    /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/,
  );
  const uses = workflow.split("\n").filter((line) => line.includes("uses:"));
  assert.equal(uses.length, 1);
  for (const line of uses)
    assert.match(line, /uses: [\w/-]+@[0-9a-f]{40} # \S+/);
});

const setup = readFileSync(new URL("gate-setup.sh", import.meta.url), "utf8");
const toolInstalls =
  /\b(apt-get|apt|pip|pip3|npm|cpanm|rustup|alr|sudo|gem|brew|snap)\b|cargo install|go install/;
const setupCommands = setup
  .split("\n")
  .filter((line) => !line.trim().startsWith("#"))
  .join("\n");
test("Given gate-setup.sh, when read, then it installs no tool", () => {
  assert.doesNotMatch(setupCommands, toolInstalls);
  assert.match(setup, /cargo fetch --locked/);
});
test("Given a gate-setup.sh with an apt install, when checked, then it fails", () => {
  assert.match("sudo apt-get install -y clang-tidy\n", toolInstalls);
});
test("Given ci.yml, when read, then the gate job runs in the shared image by digest", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m,
  );
  assert.match(
    workflow,
    /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046\n/,
  );
});
test("Given ci.yml, when read, then the checkout has fetch-depth 0", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /uses: actions\/checkout@[0-9a-f]{40} # v[\d.]+\n\s+with:\n\s+fetch-depth: 0\n/,
  );
});
test("Given ci.yml, when read, then safe.directory is set for the workspace", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/,
  );
});

const workflowNames = ["release-ci.yml", "wheels.yml", "c-release.yml"];
const libraryValues = {
  LIB_CRATE: "ricemath-quad",
  LIB_CAPI_PACKAGE: "ricemath-quad-capi",
  LIB_CAPI_FILE: "ricemath_quad_capi",
  LIB_HEADER: "ricemath_quad.h",
  LIB_WASM_PACKAGE: "ricemath-quad-wasm",
  LIB_PYTHON_PACKAGE: "pyrmathquad",
};
function workflowText(name) {
  return readFileSync(new URL(name, import.meta.url), "utf8");
}
test("Given the local template guide, when read, then it lists this library's values", () => {
  const guide = readFileSync(
    new URL("../../docs/ci-template.md", import.meta.url),
    "utf8",
  );
  for (const [key, value] of Object.entries(libraryValues))
    assert.ok(
      guide.replace(/[ \t]+/g, " ").includes(`| \`${key}\` | \`${value}\` |`),
      key,
    );
});
test("Given platform workflows, when compared, then release jobs use the pinned templates", () => {
  for (const name of ["release-ci.yml", "c-release.yml"]) {
    let template = readFileSync(
      new URL(`../../docs/sources/ci-template/${name}`, import.meta.url),
      "utf8",
    );
    template = template
      .replaceAll("ricemath-roots", "ricemath-quad")
      .replaceAll("ricemath_roots", "ricemath_quad")
      .replaceAll("pyrmathroots", "pyrmathquad");
    assert.equal(workflowText(name), template, name);
  }
  for (const name of workflowNames) {
    const workflow = workflowText(name);
    for (const [key, value] of Object.entries(libraryValues)) {
      if (workflow.includes(`  ${key}:`))
        assert.ok(workflow.includes(`  ${key}: ${value}\n`), `${name}: ${key}`);
    }
  }
});
test("Given release-ci.yml, when read, then each job tests the unpacked package", () => {
  const text = workflowText("release-ci.yml");
  const jobs = text.split(/\n  (?=native:|musl:|emulated:)/).slice(1);
  assert.equal(jobs.length, 3);
  for (const job of jobs) {
    assert.match(job, /cargo package --no-verify --allow-dirty --locked/);
    assert.match(job, /tar -xzf/);
    assert.match(job, /cargo test --release|cross test --release/);
  }
  const [native, musl, emulated] = jobs;
  for (const job of [native, musl, emulated])
    assert.match(job, /expected exactly one \.crate file/);
  assert.match(native, /cygpath -u/);
  assert.match(musl, /CARGO_TARGET_DIR:-target/);
  assert.match(emulated, /CROSS_CONFIG=.*\.github\/cross\.toml/);
  assert.match(native, /CARGO_TARGET_DIR="\$GITHUB_WORKSPACE\/target\/package-test"/);
});
test("Given wheel jobs, when replayed, then both paths use this library's fixture tests", () => {
  const wheels = workflowText("wheels.yml").split("\n  sdist:")[0];
  assert.doesNotMatch(wheels, /roots|wheel_replay\.py/);
  for (const file of ["test_replay.py", "test_parity.py", "test_readme.py"])
    assert.equal(wheels.split(file).length - 1, 2, file);
  assert.equal(wheels.split("> catalog_results.tsv").length - 1, 2);
});

test("Given all workflows, when checked, then each owns its jobs and uses portable runners and flags", () => {
  for (const name of readdirSync(new URL("./", import.meta.url)).filter(
    (name) => /\.ya?ml$/.test(name),
  )) {
    const workflow = workflowText(name);
    assert.doesNotMatch(
      workflow,
      /macos-1[34]\b|-march=native|target-cpu=native/,
      name,
    );
    for (const line of workflow.split("\n")) {
      if (/^\s*(?:-\s*)?uses:/.test(line))
        assert.doesNotMatch(line, /[^\s]+\/\.github\/workflows\//, name);
    }
  }
});

// Maven and NuGet ship the baseline archives of the older targets: no level builds, no Windows on ARM64 yet.
function shippedMatrix(text) {
  return text
    .split("- target: ")
    .slice(1)
    .filter((block) => /level: baseline\n/.test(block) && !block.startsWith("aarch64-pc-windows"))
    .map((block) => [block.split("\n")[0], /os: (\S+)/.exec(block)[1]]);
}
test("Given the Maven workflow, when started manually, then publishing is disabled even for a tag", () => {
  const workflow = workflowText("maven.yml");
  const publish = workflow.slice(workflow.indexOf("\n  publish:"));
  assert.match(publish, /if: github\.event_name == 'push' && github\.ref_type == 'tag' && startsWith\(github\.ref_name, 'v'\)/);
  assert.match(publish, /environment: maven-central/);
  for (const line of workflow.split("\n").filter((line) => /\buses:/.test(line))) {
    assert.match(line, /uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} #/);
    assert.doesNotMatch(line, /\/\.github\/workflows\//);
  }
  const matrix = (text) => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((match) => match.slice(1));
  assert.deepEqual(matrix(workflow), shippedMatrix(workflowText("c-release.yml")));
  assert.doesNotMatch(workflow, /java\/stage\//);
  assert.match(workflow, /path: java\/target\/stage\/native/);
});

test("Given the NuGet workflow, when read, then only a v tag publishes and every action has a full commit id", () => {
  const workflow = workflowText("nuget.yml");
  const publish = workflow.slice(workflow.indexOf("\n  publish:"));
  assert.match(publish, /if: github\.event_name == 'push' && github\.ref_type == 'tag' && startsWith\(github\.ref_name, 'v'\)/);
  assert.match(publish, /environment: nuget/);
  assert.match(publish, /NUGET_API_KEY/);
  assert.equal(workflow.split("nuget push").length - 1, 1);
  assert.match(workflow, /tags: \['v\*'\]/);
  for (const line of workflow.split("\n").filter((line) => /\buses:/.test(line))) {
    assert.match(line, /uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} #/);
    assert.doesNotMatch(line, /ricemath\//);
    assert.doesNotMatch(line, /\/\.github\/workflows\//);
  }
  const matrix = (text) => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((match) => match[2]);
  const nuget = [...workflow.matchAll(/- rid: (\S+)\n\s+os: (\S+)/g)].map((match) => match[2]);
  assert.deepEqual(nuget, shippedMatrix(workflowText("c-release.yml")).map((entry) => entry[1]));
});
