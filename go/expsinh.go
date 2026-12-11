package quad

import (
	"errors"
	"math"
)

type expSinhNodes[T Float] struct{ endpoint, direction T }

// at returns the abscissa and weight of node t; ok is false when it is not representable.
func (n expSinhNodes[T]) at(t T) (x, weight T, ok bool) {
	halfPi := T(math.Pi / 2)
	distance := exp(halfPi * sinh(t))
	x, weight = T(n.direction*distance)+n.endpoint, halfPi*cosh(t)*distance
	return x, weight, x != n.endpoint && finite(x) && finite(weight)
}

// walk visits the nodes of a level, center first on the first level; visit returns false to end a side.
func (n expSinhNodes[T]) walk(h T, stride uint32, first bool, visit func(x, w T, center bool) (bool, error)) error {
	if x, w, ok := n.at(0); first && ok {
		if _, err := visit(x, w, true); err != nil {
			return err
		}
	}
	for _, side := range [2]T{-1, 1} {
		for i := uint32(1); ; i += stride {
			x, w, ok := n.at(side * T(i) * h)
			if !ok {
				break
			}
			more, err := visit(x, w, false)
			if err != nil {
				return err
			}
			if !more {
				break
			}
		}
	}
	return nil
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
		first, stride, left := r.Steps == 0, uint32(2), opts.MaxEvaluations-r.Evaluations
		if first {
			stride = 1
		}
		if err := nodes.count(h, stride, first, left); err != nil {
			return r, budgetErr(err)
		}
		sum, calls, bad := sign*r.Value*T(0.5), uint32(0), false
		if first {
			sum = 0
		}
		err := nodes.walk(h, stride, first, func(x, w T, center bool) (bool, error) {
			if bad {
				return false, nil
			}
			v, e := eval(f, x)
			if e != nil {
				return false, e
			}
			term := w * v
			calls++
			if center {
				sum = term
				return true, nil
			}
			sum = T(h*term) + sum
			bad = !finite(sum)
			return !bad && fabs(term) > epsilon[T]()*fabs(sum/h), nil
		})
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
		r.Value, r.Steps = value, r.Steps+1
		if r.Abserr <= opts.Tolerance(value) {
			r.Status = StatusConverged
			return r, nil
		}
		h *= T(0.5)
	}
}

// count walks a level and returns errOverBudget once the nodes pass left.
func (n expSinhNodes[T]) count(h T, stride uint32, first bool, left uint32) error {
	needed := uint32(0)
	err := n.walk(h, stride, first, func(_, _ T, _ bool) (bool, error) { needed++; return needed <= left, nil })
	if err == nil && needed > left {
		return errOverBudget
	}
	return err
}

var errOverBudget = errors.New("quad: evaluation budget reached")

// budgetErr turns the over-budget marker into a nil error: the caller returns the result so far.
func budgetErr(err error) error {
	if errors.Is(err, errOverBudget) {
		return nil
	}
	return err
}
