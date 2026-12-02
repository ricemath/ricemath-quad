Plan: add benches/batch.rs (std only, child process per kernel), docs/benchmarks.md from a real run, tests/benchmarks_doc.rs, README section, [[bench]] table.
README has no "## C library" heading (bullet under "## Use other languages"); section inserted before that heading.
Done: benches/batch.rs (clippy clean), Cargo.toml [[bench]], tests/benchmarks_doc.rs, README section.
Blocked: `cargo bench` needs approval in this session, so docs/benchmarks.md is not generated (no hand-typed numbers). The test benchmarks_doc fails until it is.
Next: run `cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"`, then the test, then tools/gate.sh.
