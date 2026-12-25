package quad

import (
	"cmp"
	"math"
	"slices"
)

// QAGP integrates a finite interval with the 21-point pair, starting from the pieces that your
// break points make, then bisects and extrapolates as QAGS does (QUADPACK dqagp).
//
// The points must lie strictly between a and b, in order from a toward b, and fewer than the
// workspace capacity. Empty points call QAGS. Reversed limits negate the value. Limits and
// points use coordinate units; the integral and Abserr use integrand units times coordinate
// units; Epsrel is dimensionless. Invalid options, limits or points give ErrInvalidInput, and a
// non-finite integrand value gives ErrNonFiniteValue; an error in f is never hidden.
func QAGP[T Float](f func(T) T, a, b T, points []T, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return Integral[T]{}, err
	}
	if work == nil {
		return Integral[T]{}, &InvalidInputError{"workspace must be nonnil"}
	}
	if err := checkPoints(a, b, points, work); err != nil {
		return Integral[T]{}, err
	}
	if len(points) == 0 {
		return QAGS(f, a, b, opts, work)
	}
	rl := func(x, y T) (RuleEstimate[T], error) { return apply(f, x, y, PairGk21) }
	work.Clear()
	out := Integral[T]{Abserr: T(math.Inf(1)), Status: StatusEvaluationLimit}
	count := uint32(1)
	for range points {
		count++
	}
	if count > opts.MaxEvaluations/21 {
		return out, nil
	}
	first, err := seedPieces(rl, a, b, points, work)
	if err != nil {
		return out, err
	}
	out.Value, out.Abserr, out.Evaluations, out.Steps, out.Status = first.Result, first.Abserr, 21*count, count, StatusConverged
	errbnd := opts.Tolerance(first.Result)
	if first.Abserr <= T(T(100)*epsilon[T]())*first.Resabs && first.Abserr > errbnd {
		out.Status = StatusRoundoff
	}
	if first.Abserr <= errbnd || out.Status != StatusConverged {
		return out, nil
	}
	errsum, done := prepareSegments(work, first.Abserr, &out)
	if done {
		return out, nil
	}
	return bisectPieces(rl, b, opts, work, first, out, errsum, errbnd)
}

func checkPoints[T Float](a, b T, points []T, work *Workspace[T]) error {
	lo := a
	ordered := true
	for _, hi := range points {
		ordered = ordered && ((a < b && lo < hi && hi < b) || (a > b && lo > hi && hi > b))
		lo = hi
	}
	if len(points) >= work.Capacity() || !ordered {
		return &InvalidInputError{"points"}
	}
	return nil
}

// seedPieces applies the rule to each piece that the break points make and stores the segments.
func seedPieces[T Float](rl func(x, y T) (RuleEstimate[T], error), a, b T, points []T, work *Workspace[T]) (RuleEstimate[T], error) {
	var first RuleEstimate[T]
	lo := a
	for _, hi := range append(slices.Clone(points), b) {
		r, err := rl(lo, hi)
		if err != nil {
			return first, err
		}
		first.Result += r.Result
		first.Abserr += r.Abserr
		first.Resabs += r.Resabs
		level := uint32(0)
		if r.Abserr != 0 && r.Abserr == r.Resasc {
			level = 1
		}
		work.segments = append(work.segments, Segment[T]{lo, hi, r.Result, r.Abserr, level})
		lo = hi
	}
	return first, nil
}

// prepareSegments resets the levels and reports whether the first pass already ends the run.
func prepareSegments[T Float](work *Workspace[T], firstErr T, out *Integral[T]) (T, bool) {
	for i := range work.segments {
		if work.segments[i].Level != 0 {
			work.segments[i].Abserr = firstErr
		}
		work.segments[i].Level = 0
	}
	_, errsum := work.Sums()
	if work.Len() == work.Capacity() {
		out.Abserr, out.Status = errsum, StatusSubdivisionLimit
		return errsum, true
	}
	return errsum, false
}

// bisectPieces runs the bisection and extrapolation loop on the seeded pieces.
func bisectPieces[T Float](rl func(x, y T) (RuleEstimate[T], error), b T, opts Options[T], work *Workspace[T], first RuleEstimate[T], out Integral[T], errsum, errbnd T) (Integral[T], error) {
	s := &run[T]{
		work: work, opts: opts, rule: rl, out: out, points: 21, area: first.Result, errsum: errsum, errbnd: errbnd,
		levels: true, levelMax: 1,
	}
	s.table.Append(s.area)
	s.out.Abserr = maxValue[T]()
	s.small, s.erlarg, s.ertest = T(0.375)*fabs(b-work.segments[0].Lo), errsum, errbnd
	s.order = make([]int, work.Capacity())
	for i := range work.segments {
		s.order[i] = i
	}
	slices.SortStableFunc(s.order[:work.Len()], func(i, j int) int { return cmp.Compare(work.segments[j].Abserr, work.segments[i].Abserr) })
	s.index = s.order[0]
	if err := s.loop(); err != nil {
		return s.out, err
	}
	s.finish(fabs(first.Result) >= T(1-T(50)*epsilon[T]())*first.Resabs, first.Resabs)
	if s.out.Abserr < 0 {
		_, s.out.Abserr = work.Sums()
	}
	return s.out, nil
}
