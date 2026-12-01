package quad

// Romberg integrates finite limits using at most 20 Richardson levels.
func Romberg[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error) {
	r := Integral[T]{}
	if err := opts.Validate(); err != nil {
		return r, err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return r, err
	}
	if a == b {
		return r, nil
	}
	r.Abserr, r.Status = maxValue[T](), StatusEvaluationLimit
	if opts.MaxEvaluations < 2 {
		return r, nil
	}
	fa, err := eval(f, a)
	if err != nil {
		return r, err
	}
	fb, err := eval(f, b)
	if err != nil {
		return r, err
	}
	var table [20]T
	width := b - a
	table[0] = T(width*T(.5)) * (fa + fb)
	r.Value, r.Evaluations, r.Steps = table[0], 2, 1
	for k := uint32(1); k < 20; k++ {
		n := uint32(1) << (k - 1)
		if n > opts.MaxEvaluations-r.Evaluations {
			return r, nil
		}
		h, sum := width/T(uint32(1)<<k), T(0)
		for i := uint32(0); i < n; i++ {
			y, err := eval(f, T(T(2*i+1)*h)+a)
			if err != nil {
				return r, err
			}
			sum += y
		}
		rombergExtrapolate(&table, k, h, sum)
		r.Abserr, r.Value, r.Evaluations, r.Steps = fabs(table[k]-r.Value), table[k], r.Evaluations+n, r.Steps+1
		if k >= 5 && r.Abserr <= opts.Tolerance(r.Value) {
			r.Status = StatusConverged
			return r, nil
		}
	}
	r.Status = StatusNoConvergence
	return r, nil
}

func rombergExtrapolate[T Float](table *[20]T, k uint32, h, sum T) {
	previous, power := table[0], T(1)
	table[0] = T(T(.5)*table[0]) + T(h*sum)
	for j := uint32(1); j <= k; j++ {
		power *= 4
		table[j], previous = table[j-1]+(table[j-1]-previous)/(power-1), table[j]
	}
}
