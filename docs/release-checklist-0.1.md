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

Extra paths in `include` (each one is also in the tuple `EXTRA` of the gate step), and the test
that reads each:

- `PLAN.md`, `docs/sverif/report.md`, `python/ricemath_quad/__init__.pyi`, `spec/qagp.yaml`:
  `include_str!` in `tests/sverif.rs`.
- `spec/**`: `tests/doc_examples.rs` and `tests/validation_pages.rs` (`read_dir("spec")`).
- `docs/metadata.toml`, `docs/guide/**`, `docs/c-api.md`, `docs/wasm.md`, `docs/python.md`,
  `docs/perl.md`, `docs/go.md`, `docs/excel.md`: `tests/doc_examples.rs`.
- `docs/validation/**`, `docs/validation-report.json`: `tests/validation_pages.rs`.
- `docs/benchmarks.md`, `benches/batch.rs`: `tests/benchmarks_doc.rs`.
- `tools/oracle/rules.py`: `tests/generated_table_formatting.rs` (its Python check reads it).

`python/pyo3/ricemath_quad_pyo3.pyi` (read by `include_str!` in `tests/sverif.rs`) is not in the
list: `python/pyo3/` has its own `Cargo.toml`, and cargo never packs files of another package.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate `ricemath-quad`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-quad-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments: create `crates-io` with required reviewers.
3. Later versions: push the tag `v<version>`; `.github/workflows/release.yml` checks the gate and
   the tag, then publishes only a version that is not on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.58s` (pass).
- `cargo test --offline` in a copy of `package/ricemath-quad-0.1.0/` in a temporary folder outside
  the repository: FAILS. Last error line:
  `error: could not compile `ricemath-quad` (test "sverif") due to 1 previous error`
  (cause: `` couldn't read `tests/../python/pyo3/ricemath_quad_pyo3.pyi` ``). With that one
  `include_str!` replaced by `""` in the copy only, one more test fails:
  `package_and_repository_metadata_limits` (`tests/doc_examples.rs:113`), because cargo rewrites
  `keywords` of the packed `Cargo.toml` as a multi-line array; last line
  `error: test failed, to rerun pass `--test doc_examples``. Every other test target passes.
  Both causes are in `tests/`, which this row may not change; the owner decides the fix.
  The temporary folder was removed.
