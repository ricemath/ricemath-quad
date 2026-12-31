I will inspect the uncertainty APIs and their existing tests for the audit point.
I will add a deterministic Monte Carlo comparison that can detect an incorrect derivative.
I will preserve generated fixtures and use only existing repository sources.
I will run the focused Rust tests, page checks, formatting and clippy; the factory runs the full gate.
The CodeGraph index is empty. Existing uncertainty tests use hand cases, with no Monte Carlo comparison; I am checking the independent, covariance, common and coordinate APIs.
