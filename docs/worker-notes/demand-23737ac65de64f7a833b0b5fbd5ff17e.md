Review the existing Go documentation change and the reported 436-line budget failure.
Reduce added lines within the authorized files while preserving all examples and document checks.
Run the focused Go examples/document tests and tools/gate.sh; record the outcome here.
Reflowed prose without changing examples; focused tests initially hit a read-only Go cache, so rerunning with GOCACHE under /tmp.
Shortened optional prose and reflowed docs/go.md to 186 lines; retained all required sections, mappings and checked snippets. Started the full gate.
