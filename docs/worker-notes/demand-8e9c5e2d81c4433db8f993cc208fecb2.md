# Worker notes: QUAD-REFACTORY-14 (go lint sites)
Plan: find the 5 Go lint sites (gocritic x3, errcheck, govet) in the listed go files and fix them
with behaviour unchanged; no //nolint markers exist and baseline.txt lists none of these files,
so baseline changes only if a count is present. Run go vet / go test and tools/gate.sh.
