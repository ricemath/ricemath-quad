Review the existing Go documentation change and the reported 436-line budget failure.
Reduce added lines within the authorized files while preserving all examples and document checks.
Run the focused Go examples/document tests and tools/gate.sh; record the outcome here.
Reflowed prose without changing examples; focused tests initially hit a read-only Go cache, so rerunning with GOCACHE under /tmp.
Shortened optional prose and reflowed docs/go.md to 186 lines; retained all required sections, mappings and checked snippets. Started the full gate.
All seven examples and both document tests pass under the race detector; the gate has passed Rust, C and WebAssembly checks and reached Go.
Confirmed changing the documented QAGS output fails with its document line number; restored it. Gate hit staticcheck cache permissions; rerunning with all caches under /tmp.
Staticcheck and golangci-lint now pass (zero issues); the restored documentation is under the budget and the gate is running race tests and cross builds.
All runtime tests passed; waiting for the five cross builds to finish with the fresh writable cache.
Finished: tools/gate.sh exited 0 with final line GATE GREEN; focused examples/docs and the output mutation check passed. Total task additions including these notes: 397 lines.
