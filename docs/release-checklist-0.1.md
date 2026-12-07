# Release 0.1.0 checklist for the owner

Release preparation only: version 0.1.0 is not published, and `publish = false` remains set.
The owner performs these steps for the first publish:

1. Remove `publish = false` from `Cargo.toml`.
2. Run `nice -n 10 tools/gate.sh`; require exit 0 and the final line `GATE GREEN`.
3. Run `nice -n 10 cargo package --offline --locked --list` and review the package contents.
4. Run `nice -n 10 cargo publish --dry-run` and review the result.
5. Run `nice -n 10 cargo publish`.
6. Tag the published commit `v0.1.0`.

The preparation task does not run either publish command or create a tag.

## Package contents

The exact `cargo package --offline --locked --list` command refused the uncommitted
release edits. The following list was obtained with
`nice -n 10 cargo package --offline --locked --list --allow-dirty`, which includes
the current release edits. Repeat step 3 on the committed release before publishing.

`tests/fixtures/` is included in the package.
`tools/` is included in the package.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-3f3c3fec3a3d479496e62adf90dc2265.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/adaptive_simpson.yaml`
- `spec/epsilon_table.yaml`
- `spec/exp_sinh.yaml`
- `spec/gauss_kronrod.yaml`
- `spec/gauss_legendre.yaml`
- `spec/qag.yaml`
- `spec/qagi.yaml`
- `spec/qags.yaml`
- `spec/romberg.yaml`
- `spec/simpson.yaml`
- `spec/sinh_sinh.yaml`
- `spec/tanh_sinh.yaml`
- `spec/trapezoid.yaml`
- `spec/trapezoid_x.yaml`
- `src/adaptive_simpson.rs`
- `src/exp_sinh.rs`
- `src/extrapolation.rs`
- `src/float.rs`
- `src/gauss.rs`
- `src/generated/tables.rs`
- `src/kronrod.rs`
- `src/lib.rs`
- `src/options.rs`
- `src/outcome.rs`
- `src/qag.rs`
- `src/qagi.rs`
- `src/qags.rs`
- `src/romberg.rs`
- `src/sampled.rs`
- `src/sinh_sinh.rs`
- `src/tanh_sinh.rs`
- `src/workspace.rs`
- `tests/adaptive_simpson.rs`
- `tests/catalog.rs`
- `tests/common/catalog.rs`
- `tests/common/mod.rs`
- `tests/common/replay.rs`
- `tests/exp_sinh.rs`
- `tests/extrapolation.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/fixtures/problems.tsv`
- `tests/fixtures/problems_f32.tsv`
- `tests/fixtures/rules.tsv`
- `tests/fixtures/rules_f32.tsv`
- `tests/fixtures/samples.tsv`
- `tests/fixtures/samples_f32.tsv`
- `tests/fixtures/sequences.tsv`
- `tests/fixtures/sequences_f32.tsv`
- `tests/fixtures.rs`
- `tests/gauss_legendre.rs`
- `tests/kronrod.rs`
- `tests/qag.rs`
- `tests/qagi.rs`
- `tests/qags.rs`
- `tests/replay_guard.rs`
- `tests/romberg.rs`
- `tests/sampled.rs`
- `tests/sinh_sinh.rs`
- `tests/tanh_sinh.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/problems.py`
- `tools/oracle/rules.py`

## crates.io package

The `include` key of `Cargo.toml` limits the package to the Rust crate and its release files. The
gate step `crates.io package: file list and size` fails on a path outside the allowed set, on a
missing required file, on a failing `cargo package --list`, and on an archive over 5000000 bytes.

Output line of the gate step:

    crates.io package: 134 files, archive 457470 bytes

Extra paths in `include` (tuple `EXTRA` of the gate step): none. The package holds the crate and
the tests of its functions, not the tests of the repository (owner decision 2026-12-07).

Test files left out of the package with a `!/tests/<file>.rs` entry in `include` (no test file is
changed; each one checks the repository, not the crate's functions, and does not build or pass in
the packed copy):

- `tests/sverif.rs`: `include_str!` of `PLAN.md`, `spec/qagp.yaml`, `docs/sverif/report.md` and
  the `.pyi` files under `python/` (`python/pyo3/` is a nested package that cargo never packs).
- `tests/doc_examples.rs`: reads `docs/` pages, `spec/` and the repository `Cargo.toml` text
  (cargo rewrites the packed `Cargo.toml`, so its `keywords` line check fails).
- `tests/validation_pages.rs`: reads `spec/` and `docs/validation/`.
- `tests/benchmarks_doc.rs`: reads `docs/benchmarks.md` and `benches/batch.rs`.
- `tests/generated_table_formatting.rs`: runs a check that reads `tools/oracle/rules.py`.

cargo also leaves out the test targets `properties` and `edge_inputs` (files under `tools/lint/`)
and the benchmark `batch` (`benches/batch.rs`); it prints a warning for each.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate `ricemath-quad`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-quad-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments: create `crates-io` with required reviewers.
3. Later versions: push the tag `v<version>`; `.github/workflows/release.yml` checks the gate and
   the tag, then publishes only a version that is not on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s` (pass).
- `cargo test --offline` in a copy of `package/ricemath-quad-0.1.0/` in a temporary folder outside
  the repository, last line: `all doctests ran in 0.85s; merged doctests compilation took 0.81s`
  (pass, exit 0; every test target and doc test passed). The temporary folder was removed.
