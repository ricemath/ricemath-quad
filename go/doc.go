// Package quad calculates definite integrals of a function of one variable.
// It is a port of the Rust crate of this repository.
//
// The package is pure Go. It uses the standard library only and needs no cgo.
//
// # Routines
//
// Fixed rules: [GaussLegendre] and [GaussKronrod].
// Adaptive routines: [QAG], [QAGS], [QAGI], [TanhSinh], [ExpSinh], [SinhSinh], [Romberg] and [AdaptiveSimpson].
// Rules for sampled data: [Trapezoid], [TrapezoidX] and [Simpson].
// Use [NewWorkspace] to make the workspace that [QAG], [QAGS] and [QAGI] need.
// Use [DefaultOptions] to get the default tolerances.
//
// # Types
//
// The type set [Float] is ~float32 | ~float64, so named types are accepted.
// A callback has the type func(T) T.
//
// # Errors
//
// Each routine returns a result and an error. Check the error before you use the result.
// [ErrInvalidInput] and [ErrNonFiniteValue] are sentinel errors: use errors.Is to classify them.
// Use errors.As with [InvalidInputError] or [NonFiniteValueError] to read the detail.
// A nil error can come with an unconverged result: check the Status of the result.
//
// # Examples
//
// See the examples in example_test.go and the document docs/go.md of the repository.
package quad
