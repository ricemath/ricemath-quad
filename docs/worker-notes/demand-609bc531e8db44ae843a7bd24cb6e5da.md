I read PLAN.md and confirmed the crate is the no_std Rust integrator described there.
The worker-notes directory was absent, so I created it and recorded this run before continuing.
Next I am checking the merged base files, number-core API, and existing error/export layout before adapting the supplied module.
The vendor snapshot exists and exposes Fraction constructors, checked arithmetic, and exact float conversion; Error is a generic public enum in outcome.rs.
The root and pyo3 are separate Cargo workspaces with lockfiles, so both need the local patch and refreshed locks; the root package exclusion already omits vendor.
I am now adding the core dependency, implementing number.rs with Error adaptations, and updating root exports/docs plus the Go export-count test.
Focused number tests pass 4/4, clippy with -D warnings passes, formatting and lint baseline checks pass, and NOTICE check passes.
The pyo3 workspace builds with its lockfile, Go tests pass (including exported-function count), crate doctests pass 73/73, and cargo package --list passes with --allow-dirty.
I did not run the 22-minute whole gate because the session instructions prohibit it; final review is complete and the factory will run it on the resulting head.
