package quad

import "math"

// Go's math uses different algorithms from libm 0.2.16 for exp, expm1, ln,
// ln1p, powf, sin, cos, sinh, cosh and tanh. Kronrod abserr (powf(1.5)) and
// double exponential nodes and weights can differ in their last bits from Rust;
// Go tests therefore check fixture tolerances rather than equal bits.
func is32[T Float]() bool { return T(math.Nextafter(1, 2)) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}

func minPositive[T Float]() T {
	if is32[T]() {
		return 0x1p-126
	}
	return 0x1p-1022
}

func maxValue[T Float]() T {
	if is32[T]() {
		return math.MaxFloat32
	}
	v := math.MaxFloat64
	return T(v)
}

func fmin[T Float](x, y T) T {
	if x < y || math.IsNaN(float64(y)) {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y || math.IsNaN(float64(y)) {
		return x
	}
	return y
}
func fabs[T Float](x T) T        { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }
func ceil[T Float](x T) T        { return T(math.Ceil(float64(x))) }
func copysign[T Float](x, y T) T { return T(math.Copysign(float64(x), float64(y))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func expm1[T Float](x T) T       { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T        { return T(math.Log1p(float64(x))) }
func powf[T Float](x, y T) T     { return T(math.Pow(float64(x), float64(y))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func sinh[T Float](x T) T        { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T        { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T        { return T(math.Tanh(float64(x))) }
func finite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func checkFiniteLimits[T Float](a, b T) error {
	if !finite(a) || !finite(b) {
		return &InvalidInputError{"the limits must be finite"}
	}
	return nil
}

func eval[T Float](f func(T) T, x T) (T, error) {
	value := f(x)
	if !finite(value) {
		return 0, &NonFiniteValueError[T]{x, value}
	}
	return value, nil
}
