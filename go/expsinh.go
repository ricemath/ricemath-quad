package quad

import "math"

type expSinhNodes[T Float] struct{ endpoint, direction T }

// at returns the abscissa and weight of node t; ok is false when it is not representable.
func (n expSinhNodes[T]) at(t T) (x, weight T, ok bool) {
	halfPi := T(math.Pi / 2)
	distance := exp(halfPi * sinh(t))
	x = T(n.direction*distance) + n.endpoint
	weight = halfPi * cosh(t) * distance
	if x == n.endpoint || !finite(x) || !finite(weight) {
		return 0, 0, false
	}
	return x, weight, true
}

// fits counts the new nodes of a level and reports whether they fit in left evaluations.
func (n expSinhNodes[T]) fits(h T, stride uint32, first bool, left uint32) bool {
	needed := uint32(0)
	if _, _, ok := n.at(0); first && ok {
		needed = 1
	}
	for _, side := range [2]T{-1, 1} {
		for i := uint32(1); ; i += stride {
			if _, _, ok := n.at(side * T(i) * h); !ok {
				break
			}
			if needed >= left {
				return false
			}
			needed++
		}
	}
	return needed <= left
}

// level adds the new nodes to the trapezoid sum and returns the calls made.
func (n expSinhNodes[T]) level(f func(T) T, h, prev, sign T, stride uint32, first bool) (sum T, calls uint32, bad bool, err error) {
	if !first {
		sum = prev * T(0.5)
	}
	sum *= sign
	if x, weight, ok := n.at(0); first && ok {
		v, e := eval(f, x)
		if e != nil {
			return 0, calls, false, e
		}
		sum, calls = weight*v, 1
	}
	for _, side := range [2]T{-1, 1} {
		for i := uint32(1); ; i += stride {
			x, weight, ok := n.at(side * T(i) * h)
			if !ok {
				break
			}
			v, e := eval(f, x)
			if e != nil {
				return sum, calls, false, e
			}
			term := weight * v
			calls++
			sum = T(h*term) + sum
			if !finite(sum) {
				return sum, calls, true, nil
			}
			if fabs(term) <= epsilon[T]()*fabs(sum/h) {
				break
			}
		}
	}
	return sum, calls, false, nil
}

// ExpSinh integrates over exactly one infinite limit with the exp-sinh substitution.
func ExpSinh[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error) {
	r := Integral[T]{Abserr: maxValue[T](), Status: StatusEvaluationLimit}
	if err := opts.Validate(); err != nil {
		return r, err
	}
	if math.IsNaN(float64(a)) || math.IsNaN(float64(b)) || finite(a) == finite(b) {
		return r, &InvalidInputError{"exactly one limit must be infinite"}
	}
	sign, endpoint, infinite, direction := T(1), a, b, T(1)
	if b < a {
		sign = -1
	}
	if !finite(a) {
		endpoint, infinite = b, a
	}
	if infinite < 0 {
		direction = -1
	}
	nodes, h := expSinhNodes[T]{endpoint, direction}, T(1)
	for {
		first, stride := r.Steps == 0, uint32(2)
		if first {
			stride = 1
		}
		if !nodes.fits(h, stride, first, opts.MaxEvaluations-r.Evaluations) {
			return r, nil
		}
		sum, calls, bad, err := nodes.level(f, h, r.Value, sign, stride, first)
		r.Evaluations += calls
		if err != nil {
			return r, err
		}
		if bad {
			r.Status = StatusBadIntegrand
			return r, nil
		}
		value := sign * sum
		r.Abserr = maxValue[T]()
		if !first {
			r.Abserr = fabs(value - r.Value)
		}
		r.Value = value
		r.Steps++
		if r.Abserr <= opts.Tolerance(value) {
			r.Status = StatusConverged
			return r, nil
		}
		h *= T(0.5)
	}
}
