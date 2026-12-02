I will inspect the repository plan, provenance, and existing pyo3 implementation.
I will complete the sampled-rule package, exceptions, stubs, and gate within the assigned paths.
I will preserve the root lockfile and verify fixture parity through focused tests and the project gate.
The package and gate step already exist in the base; fmt passed, clippy is building offline, and I am checking missing regression coverage and runtime parity.
Offline clippy and Python lint checks passed. I removed the local package build directory produced by the initial check; subsequent builds use the ignored root target/pyo3 directory.
The abi3 wheel built offline successfully. I added a package test for the exact authorized registry-crate set and workspace exclusion; focused pytest and the full gate are now running.
