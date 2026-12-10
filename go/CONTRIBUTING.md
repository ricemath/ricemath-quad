# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from spec/ in this repository. A change starts there.

## Test

- Run `go test ./...` in go/.
- Run `tools/gate.sh` in the repository root to check everything.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The lint configuration is in [.golangci.yml](.golangci.yml).

## Fixtures

The files in go/testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-quad/issues.
