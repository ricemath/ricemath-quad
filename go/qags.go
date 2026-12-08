package quad

import "math"

// QAGS integrates a finite interval with the 21-point pair and epsilon extrapolation.
func QAGS[T Float](f func(T) T, a, b T, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return Integral[T]{}, err
	}
	if work == nil {
		return Integral[T]{}, &InvalidInputError{"workspace must be nonnil"}
	}
	if a == b {
		work.Clear()
		return Integral[T]{}, nil
	}
	return qagsAdaptive(func(lo, hi T) (RuleEstimate[T], error) {
		return apply(f, lo, hi, PairGk21)
	}, a, b, PairGk21.KronrodPoints(), opts, work)
}

// qagsAdaptive is dqagse on [a, b]: bisection, roundoff counters, then epsilon extrapolation.
func qagsAdaptive[T Float](rl rule[T], a, b T, points uint32, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	work.Clear()
	out := Integral[T]{Abserr: T(math.Inf(1))}
	if work.Capacity() == 0 || points > opts.MaxEvaluations {
		out.Status = StatusEvaluationLimit
		if work.Capacity() == 0 {
			out.Status = StatusSubdivisionLimit
		}
		return out, nil
	}
	first, err := rl(a, b)
	if err != nil {
		return out, err
	}
	out.Value, out.Abserr, out.Evaluations, out.Steps = first.Result, first.Abserr, points, 1
	work.segments = append(work.segments, Segment[T]{a, b, first.Result, first.Abserr, 0})
	s := &run[T]{
		work: work, opts: opts, rule: rl, out: out, points: points,
		area: first.Result, errsum: first.Abserr, errbnd: opts.Tolerance(first.Result),
	}
	if first.Abserr <= T(T(100)*epsilon[T]())*first.Resabs && first.Abserr > s.errbnd {
		s.out.Status = StatusRoundoff
	}
	if work.Capacity() == 1 {
		s.out.Status = StatusSubdivisionLimit
	}
	if s.out.Status != StatusConverged || (first.Abserr <= s.errbnd && first.Abserr != first.Resasc) || first.Abserr == 0 {
		return s.out, nil
	}
	s.table.Append(s.area)
	s.out.Abserr = maxValue[T]()
	s.order = make([]int, work.Capacity())
	s.small, s.erlarg, s.ertest = T(0.375)*fabs(b-a), s.errsum, s.errbnd
	if loopErr := s.loop(); loopErr != nil {
		return s.out, loopErr
	}
	s.finish(fabs(first.Result) >= T(1-T(50)*epsilon[T]())*first.Resabs, first.Resabs)
	if s.out.Abserr < 0 {
		_, s.out.Abserr = work.Sums()
	}
	return s.out, nil
}
