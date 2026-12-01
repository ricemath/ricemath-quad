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
