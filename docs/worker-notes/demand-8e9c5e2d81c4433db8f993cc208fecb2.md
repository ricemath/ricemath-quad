# Worker notes: QUAD-REFACTORY-14 (go lint sites)
Plan: find the 5 Go lint sites (gocritic x3, errcheck, govet) in the listed go files and fix them
with behaviour unchanged; no //nolint markers exist and baseline.txt lists none of these files,
so baseline changes only if a count is present. Run go vet / go test and tools/gate.sh.
- Located 5 sites with strict golangci (gocritic unnamedResult x2, sloppyReassign, errcheck blank, govet shadow); fixed by naming results/renaming vars; go test . ok. Running gate.
- Final: golangci-lint (repo config) 0 issues, strict gocritic/govet/errcheck clean on the 5 files, go vet ok, go test . ok, check_lints ok. tools/gate.sh not run: needs approval in this session. baseline.txt unchanged (none of the 5 files are listed).
