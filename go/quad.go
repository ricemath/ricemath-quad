// Package quad provides numerical quadrature, porting the Rust crate in this repository.
package quad

import "math"

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float is a supported floating-point type, including named types.
type Float interface{ ~float32 | ~float64 }

// Options controls the tolerances and evaluation budget of an adaptive routine.
type Options[T Float] struct {
	Epsabs, Epsrel T
	MaxEvaluations uint32
}

// DefaultOptions returns the type's default tolerances and a budget of 100000.
func DefaultOptions[T Float]() Options[T] {
	tolerance := 1.49e-8
	if T(math.Nextafter(1, 2)) == 1 {
		tolerance = 3.45e-4
	}
	return Options[T]{T(tolerance), T(tolerance), 100000}
}

// Tolerance returns max(Epsabs, Epsrel * abs(v)).
func (o Options[T]) Tolerance(v T) T {
	return T(math.Max(float64(o.Epsabs), float64(o.Epsrel*T(math.Abs(float64(v))))))
}

// Validate checks the tolerances, QUADPACK floor and evaluation budget, in that order.
func (o Options[T]) Validate() error {
	if math.IsNaN(float64(o.Epsabs)) || math.IsInf(float64(o.Epsabs), 0) || o.Epsabs < 0 {
		return &InvalidInputError{"epsabs must be finite and at least 0"}
	}
	if math.IsNaN(float64(o.Epsrel)) || math.IsInf(float64(o.Epsrel), 0) || o.Epsrel < 0 {
		return &InvalidInputError{"epsrel must be finite and at least 0"}
	}
	epsilon := math.Nextafter(1, 2) - 1
	if T(math.Nextafter(1, 2)) == 1 {
		epsilon = float64(math.Nextafter32(1, 2) - 1)
	}
	floor64 := 0.5e-28
	floor := max(T(50)*T(epsilon), T(floor64))
	if o.Epsabs <= 0 && o.Epsrel < floor {
		return &InvalidInputError{"epsabs <= 0 needs epsrel >= max(50 * EPSILON, 0.5e-28)"}
	}
	if o.MaxEvaluations == 0 {
		return &InvalidInputError{"max_evaluations must be at least 1"}
	}
	return nil
}

// Status explains why integration stopped; values match the C API status constants.
type Status int

// Status values match RM_QUAD_STATUS_* in the C header.
const (
	StatusConverged        Status = iota // The error estimate meets the tolerance.
	StatusSubdivisionLimit               // The workspace is full.
	StatusRoundoff                       // Roundoff prevents convergence.
	StatusBadIntegrand                   // The integrand behaves badly.
	StatusNoConvergence                  // Extrapolation does not converge.
	StatusDivergent                      // The integral is probably divergent.
	StatusEvaluationLimit                // The next step exceeds the evaluation budget.
)

// Ier returns the QUADPACK code; EvaluationLimit maps to 1.
func (s Status) Ier() uint32 {
	if s == StatusEvaluationLimit {
		return 1
	}
	return uint32(s) //nolint:gosec // Valid statuses are the nonnegative C API values 0 through 6.
}

// String returns the status name, or Unknown for an unrecognized value.
func (s Status) String() string {
	names := [...]string{"Converged", "SubdivisionLimit", "Roundoff", "BadIntegrand", "NoConvergence", "Divergent", "EvaluationLimit"}
	if s < StatusConverged || s > StatusEvaluationLimit {
		return "Unknown"
	}
	return names[s]
}

// Integral holds the approximation, error estimate, work counts and stopping status.
type Integral[T Float] struct {
	Value, Abserr      T
	Evaluations, Steps uint32
	Status             Status
}

// IsConverged reports whether the error estimate meets the tolerance.
func (r Integral[T]) IsConverged() bool { return r.Status == StatusConverged }
