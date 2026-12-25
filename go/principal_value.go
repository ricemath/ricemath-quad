package quad

import "math"

// noiseFactor is the size of the rounding-noise level of the symmetric part, in units of epsilon * F.
const noiseFactor = 1000

func pvNoiseLevel[T Float](scale T) T { return T(noiseFactor) * epsilon[T]() * scale }

func pvOptions[T Float](o Options[T], level T, used, perCall uint32) Options[T] {
	o.Epsabs = fmax(o.Epsabs, level)
	left := uint32(0)
	if o.MaxEvaluations > used {
		left = o.MaxEvaluations - used
	}
	o.MaxEvaluations = max(left/perCall, 1)
	return o
}

func pvFirstBad(a, b Status) Status {
	if a == StatusConverged {
		return b
	}
	return a
}

func pvCheck[T Float](a, b, c T, opts Options[T], work *Workspace[T]) error {
	if err := opts.Validate(); err != nil {
		return err
	}
	switch {
	case !finite(a) || !finite(b) || !finite(c):
		return &InvalidInputError{"cauchy_pv requires finite a, b and c"}
	case a >= b:
		return &InvalidInputError{"cauchy_pv requires a < b"}
	case c == a || c == b:
		return &InvalidInputError{"the principal value does not exist when c equals a limit"}
	case work == nil:
		return &InvalidInputError{"workspace must be nonnil"}
	}
	return nil
}

// CauchyPV computes the principal value of the integral of f(x) / (x - c) from a to b.
// The caller gives f without the factor 1 / (x - c). The limits a < b and c are finite; the
// value and Abserr have the units of f times the units of x. Evaluations counts calls of f.
// If c is outside [a, b] the integral is an ordinary one. It returns an InvalidInputError for
// invalid options, non-finite or reversed limits, a non-finite c, c == a or c == b, and a
// NonFiniteValueError if f is not finite where it is used.
func CauchyPV[T Float](f func(T) T, a, b, c T, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	if err := pvCheck(a, b, c, opts, work); err != nil {
		return Integral[T]{}, err
	}
	if c < a || c > b {
		return QAGS(func(x T) T { return f(x) / (x - c) }, a, b, opts, work)
	}
	d := fmin(c-a, b-c)
	fc, fl, fr := f(c), f(c-d), f(c+d)
	for _, p := range [3][2]T{{c, fc}, {c - d, fl}, {c + d, fr}} {
		if !finite(p[1]) {
			return Integral[T]{}, &NonFiniteValueError[T]{p[0], p[1]}
		}
	}
	scale := fmax(fmax(fabs(fc), fabs(fl)), fabs(fr))
	level := pvNoiseLevel(scale)
	calls := uint32(3)
	sym, err := QAGS(func(t T) T {
		calls += 2
		return (f(c+t) - f(c-t)) / t
	}, 0, d, pvOptions(opts, level, 3, 2), work)
	if err != nil {
		return Integral[T]{}, err
	}
	total := Integral[T]{
		Value:       sym.Value,
		Abserr:      sym.Abserr + level + epsilon[T]()*fmax(fmax(fabs(a), fabs(b)), fabs(c))*scale/d,
		Evaluations: calls,
		Steps:       sym.Steps,
		Status:      sym.Status,
	}
	var lo, hi T
	switch {
	case c-d > a:
		lo, hi = a, c-d
	case c+d < b:
		lo, hi = c+d, b
	default:
		return total, nil
	}
	rest, err := QAGS(func(x T) T { return f(x) / (x - c) }, lo, hi, pvOptions(opts, 0, total.Evaluations, 1), work)
	if err != nil {
		return Integral[T]{}, err
	}
	total.Value += rest.Value
	total.Abserr += rest.Abserr
	total.Evaluations += rest.Evaluations
	total.Steps += rest.Steps
	total.Status = pvFirstBad(total.Status, rest.Status)
	return total, nil
}

// CauchyPVInfinite computes the principal value of the integral of f(x) / (x - c) over the
// whole line. It is the integral from 0 to infinity of (f(c + t) - f(c - t)) / t. The value
// and Abserr have the units of f times the units of x. It returns an InvalidInputError for
// invalid options or a non-finite c, and a NonFiniteValueError if f is not finite.
func CauchyPVInfinite[T Float](f func(T) T, c T, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if !finite(c) {
		return Integral[T]{}, &InvalidInputError{"cauchy_pv_infinite requires a finite c"}
	}
	fc := f(c)
	if !finite(fc) {
		return Integral[T]{}, &NonFiniteValueError[T]{c, fc}
	}
	level := pvNoiseLevel(fabs(fc))
	r, err := QAGI(func(t T) T { return (f(c+t) - f(c-t)) / t }, 0, T(math.Inf(1)),
		pvOptions(opts, level, 1, 2), work)
	if err != nil {
		return Integral[T]{}, err
	}
	r.Abserr += level
	r.Evaluations = 2*r.Evaluations + 1
	return r, nil
}
