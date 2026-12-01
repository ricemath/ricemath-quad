# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or
when started by hand. Start it from the Actions page, or run:

```sh
gh workflow run release-ci.yml --ref <branch>
```

The local `tools/gate.sh` remains the check for every change. Release CI adds
these jobs:

| Job | Runners and checks |
| --- | --- |
| `gate` | `ubuntu-latest`: the local gate, with Rust clippy and rustfmt, the `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node 22. Tools that are absent use the gate's own SKIPPED paths. |
| `native` | `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm` (Linux aarch64): release workspace tests and the C smoke test when `capi/tests/smoke.c` exists. |
| `emulated` | `ubuntu-latest`: cross-rs with QEMU user emulation for `s390x-unknown-linux-gnu` (big-endian s390x) and `riscv64gc-unknown-linux-gnu` (riscv64), running the root crate's release tests and fixture replay. |

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository. No job publishes a package or release.

The result table of each run is added to this page by hand after the run.
This change records no measured results.
