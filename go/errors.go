package quad

import (
	"errors"
	"math"
	"strconv"
)

// ErrInvalidInput identifies an invalid argument or option.
var ErrInvalidInput = errors.New("invalid input")

// ErrNonFiniteValue identifies a non-finite integrand value.
var ErrNonFiniteValue = errors.New("non-finite value")

// InvalidInputError describes the first invalid argument or option.
type InvalidInputError struct{ Reason string }

func (e *InvalidInputError) Error() string { return "invalid input: " + e.Reason }

// Is matches ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NonFiniteValueError records the argument and the non-finite integrand value.
type NonFiniteValueError[T Float] struct{ X, Value T }

func (e *NonFiniteValueError[T]) Error() string {
	return "the integrand returned " + formatFloat(e.Value) + " at x = " + formatFloat(e.X)
}

// Is matches ErrNonFiniteValue.
func (e *NonFiniteValueError[T]) Is(target error) bool { return target == ErrNonFiniteValue }

func formatFloat[T Float](v T) string {
	if math.IsInf(float64(v), 1) {
		return "inf"
	}
	if math.IsInf(float64(v), -1) {
		return "-inf"
	}
	bits := 64
	if T(math.Nextafter(1, 2)) == 1 {
		bits = 32
	}
	return strconv.FormatFloat(float64(v), 'f', -1, bits)
}
