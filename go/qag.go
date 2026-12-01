package quad

import "math"

// QAG bisects the first largest-error interval, following QUADPACK dqage.
func QAG[T Float](f func(T) T, a, b T, pair Pair, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	r := Integral[T]{}
	if err := opts.Validate(); err != nil {
		return r, err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return r, err
	}
	if work == nil || pair.Key() == 0 {
		return r, &InvalidInputError{"workspace must be nonnil and pair valid"}
	}
	work.Clear()
	if a == b {
		return r, nil
	}
	points := pair.KronrodPoints()
	if work.Capacity() == 0 || points > opts.MaxEvaluations {
		r.Abserr, r.Status = T(math.Inf(1)), StatusEvaluationLimit
		if work.Capacity() == 0 {
			r.Status = StatusSubdivisionLimit
		}
		return r, nil
	}
	first, err := apply(f, a, b, pair)
	if err != nil {
		return r, err
	}
	work.segments = append(work.segments, Segment[T]{a, b, first.Result, first.Abserr, 0})
	r.Evaluations, r.Steps = first.Evaluations, 1
	area, errsum := first.Result, first.Abserr
	return qagRefine(f, pair, opts, work, r, first, area, errsum)
}

func qagRefine[T Float](f func(T) T, pair Pair, opts Options[T], work *Workspace[T], r Integral[T], first RuleEstimate[T], area, errsum T) (Integral[T], error) {
	points, bound := pair.KronrodPoints(), opts.Tolerance(area)
	if first.Abserr <= T(T(50)*epsilon[T]())*first.Resabs && first.Abserr > bound {
		r.Status = StatusRoundoff
	}
	if work.Capacity() == 1 {
		r.Status = StatusSubdivisionLimit
	}
	done := r.Status != StatusConverged || (first.Abserr <= bound && first.Abserr != first.Resasc) || first.Abserr == 0
	iroff1, iroff2 := 0, 0
	for !done {
		if 2*points > opts.MaxEvaluations-r.Evaluations {
			r.Status = StatusEvaluationLimit
			break
		}
		index, _ := work.LargestError()
		old := work.segments[index]
		mid := (old.A + old.B) * T(.5)
		left, err := apply(f, old.A, mid, pair)
		if err != nil {
			return r, err
		}
		right, err := apply(f, mid, old.B, pair)
		if err != nil {
			return r, err
		}
		r.Evaluations, r.Steps = r.Evaluations+left.Evaluations+right.Evaluations, r.Steps+1
		area12, erro12 := left.Result+right.Result, left.Abserr+right.Abserr
		errsum += erro12 - old.Abserr
		area += area12 - old.Result
		if left.Resasc != left.Abserr && right.Resasc != right.Abserr {
			if fabs(old.Result-area12) <= T(1e-5)*fabs(area12) && erro12 >= T(.99)*old.Abserr {
				iroff1++
			}
			if work.Len()+1 > 10 && erro12 > old.Abserr {
				iroff2++
			}
		}
		s1, s2 := Segment[T]{old.A, mid, left.Result, left.Abserr, old.Level + 1}, Segment[T]{mid, old.B, right.Result, right.Abserr, old.Level + 1}
		if right.Abserr > left.Abserr {
			s1, s2 = s2, s1
		}
		work.segments[index], work.segments = s1, append(work.segments, s2)
		if errsum > opts.Tolerance(area) {
			r.Status = qagStop(old, mid, iroff1, iroff2, work.Len() == work.Capacity())
		}
		done = r.Status != StatusConverged || errsum <= opts.Tolerance(area)
	}
	r.Value, r.Abserr = work.Sums()
	return r, nil
}

func qagStop[T Float](old Segment[T], mid T, iroff1, iroff2 int, full bool) Status {
	status := StatusConverged
	if iroff1 >= 6 || iroff2 >= 20 {
		status = StatusRoundoff
	}
	if full {
		status = StatusSubdivisionLimit
	}
	if fmax(fabs(old.A), fabs(old.B)) <= T(T(100)*epsilon[T]()+1)*(fabs(mid)+T(T(1000)*minPositive[T]())) {
		status = StatusBadIntegrand
	}
	return status
}
