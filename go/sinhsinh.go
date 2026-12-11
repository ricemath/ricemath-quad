package quad

import "math"

// sinhLevel is one trapezoid step of the sinh-sinh rule on the whole line.
type sinhLevel[T Float] struct{ h T }

// at returns the abscissa and weight of node t; ok is false when it is not representable.
func (n sinhLevel[T]) at(t T) (x, weight T, ok bool) {
	halfPi := T(math.Pi / 2)
	u := halfPi * sinh(t)
	x, weight = sinh(u), halfPi*cosh(t)*cosh(u)
	return x, weight, finite(x) && finite(weight)
}

// walk visits the nodes of a level, center first on the first level; visit returns false to end a side.
func (n sinhLevel[T]) walk(stride uint32, first bool, visit func(x, w T, center bool) (bool, error)) error {
	if x, w, ok := n.at(0); first && ok {
		if _, err := visit(x, w, true); err != nil {
			return err
		}
	}
	for _, side := range [2]T{-1, 1} {
		for i := uint32(1); ; i += stride {
			x, w, ok := n.at(side * T(i) * n.h)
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

// SinhSinh integrates over the real line with the sinh-sinh substitution.
func SinhSinh[T Float](f func(T) T, opts Options[T]) (Integral[T], error) {
	r := Integral[T]{Abserr: maxValue[T](), Status: StatusEvaluationLimit}
	if err := opts.Validate(); err != nil {
		return r, err
	}
	h := T(1)
	for {
		first, stride, left := r.Steps == 0, uint32(2), opts.MaxEvaluations-r.Evaluations
		if first {
			stride = 1
		}
		nodes := sinhLevel[T]{h}
		if err := nodes.count(stride, first, left); err != nil {
			return r, budgetErr(err)
		}
		sum, calls, bad := r.Value*T(0.5), uint32(0), false
		if first {
			sum = 0
		}
		err := nodes.walk(stride, first, func(x, w T, center bool) (bool, error) {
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
		value := sum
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
func (n sinhLevel[T]) count(stride uint32, first bool, left uint32) error {
	needed := uint32(0)
	err := n.walk(stride, first, func(_, _ T, _ bool) (bool, error) { needed++; return needed <= left, nil })
	if err == nil && needed > left {
		return errOverBudget
	}
	return err
}
