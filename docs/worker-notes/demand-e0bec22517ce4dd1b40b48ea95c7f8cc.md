I’ll trace the retained source-package failure through the Python gate and packaging configuration.
I’ll verify the checked shared crate and current Cargo patch arrangement without touching vendor sources.
Then I’ll apply the minimal in-scope packaging fix and run focused Rust/Python packaging checks.
Confirmed the sdist omits vendor/ while python/pyo3/Cargo.toml has a patch into that absent path.
Added the explicitly requested direct path dependency so maturin includes the shared crate in the source package.
Next I’ll regenerate the matching lock entry, then validate package construction and source install checks.
Focused sdist build passed and archive inspection confirmed vendor/generated/num-core/Cargo.toml and fraction.rs are present.
The offline locked pyo3 cargo check passed; the lockfile now records ricemath-core as a pyo3 dependency.
Whole gate was not run per session instruction; focused package construction and locked compile cover the retained failure.
