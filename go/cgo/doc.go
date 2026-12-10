// Package quadcgo calls the Rust C API and requires cgo and its release static library.
// The pure Go package quad is the default for portable builds.
//
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does).
// Then run go test -tags ricemath_capi ./cgo/... in the folder go/.
// It does not work from the module cache.
package quadcgo
