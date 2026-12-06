I will inspect the generated-table workflow and lint baseline before changing the emitter.
I will preserve all floating point bits and fixture bytes while regenerating with pinned tools.
I will remove only resolved lint expectations, run focused checks, and run the declared gate.
Confirmed the emitter already formats literals and rustdoc; generated output is stale and Clippy fails. Regeneration and bit checks are next.
Both existing formatting regressions fail as expected; gate also detects the stale emitter hash. Locating cached pinned oracle packages for offline regeneration.
Offline system Python lacks the oracle dependencies; added tables-only regeneration to preserve fixture bytes. Checking the second package cache for exact pinned versions.
