Not caught before: 222; killed by this row: pending measurement; listed as equivalent: 0.

The C package previously compiled the shared replay helpers without invoking their
fixture-dependent checks. Their test guards skipped packages other than the core
crate, and their fixture reader resolved paths relative to the package manifest.
The new C test harness imports the existing C replay tests with a lexical `env!`
macro that resolves only `CARGO_MANIFEST_DIR` to the workspace root. No fixture is
copied or changed. The shared test guards now check for the fixture directory.

The harness runs the existing C-to-core bit comparisons and the shared replay
rejection tests. Additional assertions cover both precisions, exact rule report
counts, the Kronrod maximum error ratio, and generated problem flags. The only
shared-source edits are inside its existing `#[cfg(test)]` module.

Mutation results and individual survivor classifications will follow the completed
cargo-mutants 27.1.0 sweep. A survivor is not equivalent merely because the current
tests accept it; equivalence requires a code-level reason.

| Location | Mutation | Classification and code fact |
|---|---|---|
