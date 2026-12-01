package quad

import (
	"math"

	"github.com/ricemath/ricemath-quad-rust/go/internal/generated"
)

type rule[T Float] func(lo, hi T) (RuleEstimate[T], error)

// QAGI integrates over one or two infinite limits, following QUADPACK dqagie and dqk15i.
func QAGI[T Float](f func(T) T, a, b T, opts Options[T], work *Workspace[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if math.IsNaN(float64(a)) || math.IsNaN(float64(b)) || a == b || (finite(a) && finite(b)) || work == nil {
		return Integral[T]{}, &InvalidInputError{"qagi requires distinct limits with at least one infinite limit and a workspace"}
	}
	reversed := b < a
	lo, hi := a, b
	if reversed {
		lo, hi = b, a
	}
	bound, inf := T(0), 2
	if finite(lo) {
		bound, inf = lo, 1
	} else if finite(hi) {
		bound, inf = hi, -1
	}
	points := uint32(15)
	if inf == 2 {
		points = 30
	}
	r, err := adaptive(func(lo, hi T) (RuleEstimate[T], error) { return rule15i(f, bound, inf, lo, hi) }, 0, 1, points, opts, work)
	if reversed {
		r.Value = -r.Value
	}
	return r, err
}

func rule15i[T Float](f func(T) T, bound T, inf int, a, b T) (RuleEstimate[T], error) {
	table := generated.GK15
	centr, hlgth, dinf := T(0.5)*(a+b), T(0.5)*(b-a), T(min(inf, 1))
	mapped := func(ts ...T) ([2]T, error) {
		var out [2]T
		for sign := T(1); sign >= -1 && (sign == 1 || inf == 2); sign -= 2 {
			for i, t := range ts {
				v, err := eval(f, sign*(bound+dinf*(1-t)/t))
				if err != nil {
					return out, err
				}
				out[i] += v
			}
		}
		for i, t := range ts {
			out[i] = out[i] / t / t
		}
		return out, nil
	}
	fcs, err := mapped(centr)
	if err != nil {
		return RuleEstimate[T]{}, err
	}
	fc := fcs[0]
	resg, resk := T(table.WG[3])*fc, T(table.WGK[7])*fc
	resabs := fabs(resk)
	var fv1, fv2 [7]T
	for j := range 7 {
		absc := hlgth * T(table.XGK[j])
		fs, e := mapped(centr-absc, centr+absc)
		if e != nil {
			return RuleEstimate[T]{}, e
		}
		f1, f2 := fs[0], fs[1]
		fv1[j], fv2[j] = f1, f2
		wg := T(0)
		if j%2 == 1 {
			wg = T(table.WG[j/2])
		}
		resg = T(wg*(f1+f2)) + resg
		resk = T(T(table.WGK[j])*(f1+f2)) + resk
		resabs = T(T(table.WGK[j])*(fabs(f1)+fabs(f2))) + resabs
	}
	resasc := deviation(fc, resk*T(0.5), fv1, fv2) * hlgth
	resabs *= hlgth
	calls := uint32(15)
	if inf == 2 {
		calls = 30
	}
	return RuleEstimate[T]{resk * hlgth, ruleError(fabs((resk-resg)*hlgth), resabs, resasc), resabs, resasc, calls}, nil
}

// deviation returns the weighted deviation of the rule values from their mean, before scaling.
func deviation[T Float](fc, reskh T, fv1, fv2 [7]T) T {
	table := generated.GK15
	resasc := T(table.WGK[7]) * fabs(fc-reskh)
	for j := range 7 {
		resasc = T(T(table.WGK[j])*(fabs(fv1[j]-reskh)+fabs(fv2[j]-reskh))) + resasc
	}
	return resasc
}

// run holds the state of the dqagse loop (adaptive bisection with epsilon extrapolation).
type run[T Float] struct {
	work                         *Workspace[T]
	opts                         Options[T]
	rule                         rule[T]
	out                          Integral[T]
	table                        EpsilonTable[T]
	order                        []int
	area, errsum, errbnd, small  T
	erlarg, ertest, correc       T
	rank, index, ktmin           int
	iroff1, iroff2, iroff3       int
	extrap, noext, ierro, direct bool
	points                       uint32
}

func adaptive[T Float](rl rule[T], a, b T, points uint32, opts Options[T], work *Workspace[T]) (Integral[T], error) {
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
	s := &run[T]{work: work, opts: opts, rule: rl, out: out, points: points, area: first.Result, errsum: first.Abserr, errbnd: opts.Tolerance(first.Result)}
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
	s.small, s.erlarg, s.ertest = fabs(b-a)*T(0.375), s.errsum, s.errbnd
	positive := fabs(first.Result) >= T(1-T(50)*epsilon[T]())*first.Resabs
	if err := s.loop(); err != nil {
		return s.out, err
	}
	s.finish(positive, first.Resabs)
	return s.out, nil
}

func (s *run[T]) loop() error {
	for s.work.Len() < s.work.Capacity() {
		if 2*s.points > s.opts.MaxEvaluations-s.out.Evaluations {
			s.out.Status = StatusEvaluationLimit
			return nil
		}
		old, mid, erro12, err := s.bisect()
		if err != nil {
			return err
		}
		if s.errsum <= s.errbnd {
			s.direct = true
			return nil
		}
		if s.out.Status != StatusConverged || s.extrapolate(old, mid, erro12) {
			return nil
		}
	}
	return nil
}

// bisect splits the interval at s.index and updates the partition, counters and ranking.
func (s *run[T]) bisect() (old Segment[T], mid, erro12 T, err error) {
	w := s.work
	old = w.segments[s.index]
	mid = (old.A + old.B) * T(0.5)
	left, err := s.rule(old.A, mid)
	if err != nil {
		return old, mid, 0, err
	}
	right, err := s.rule(mid, old.B)
	if err != nil {
		return old, mid, 0, err
	}
	s.out.Evaluations += 2 * s.points
	area12 := left.Result + right.Result
	erro12 = left.Abserr + right.Abserr
	s.errsum = s.errsum + erro12 - old.Abserr
	s.area = s.area + area12 - old.Result
	if left.Resasc != left.Abserr && right.Resasc != right.Abserr {
		if fabs(old.Result-area12) <= T(1e-5)*fabs(area12) && erro12 >= T(0.99)*old.Abserr {
			if s.extrap {
				s.iroff2++
			} else {
				s.iroff1++
			}
		}
		if w.Len()+1 > 10 && erro12 > old.Abserr {
			s.iroff3++
		}
	}
	s1, s2 := Segment[T]{old.A, mid, left.Result, left.Abserr, old.Level + 1}, Segment[T]{mid, old.B, right.Result, right.Abserr, old.Level + 1}
	if right.Abserr > left.Abserr {
		s1, s2 = s2, s1
	}
	w.segments[s.index] = s1
	w.segments = append(w.segments, s2)
	s.order[w.Len()-1] = w.Len() - 1
	s.errbnd = s.opts.Tolerance(s.area)
	s.setStatus(old, mid)
	for i := 1; i < w.Len(); i++ {
		for j := i; j > 0 && w.segments[s.order[j]].Abserr > w.segments[s.order[j-1]].Abserr; j-- {
			s.order[j], s.order[j-1] = s.order[j-1], s.order[j]
		}
	}
	s.index = s.order[s.rank]
	return old, mid, erro12, nil
}

func (s *run[T]) setStatus(old Segment[T], mid T) {
	if s.iroff1+s.iroff2 >= 10 || s.iroff3 >= 20 {
		s.out.Status = StatusRoundoff
	}
	if s.iroff2 >= 5 {
		s.ierro = true
	}
	if s.work.Len() == s.work.Capacity() {
		s.out.Status = StatusSubdivisionLimit
	}
	if fmax(fabs(old.A), fabs(old.B)) <= T(T(100)*epsilon[T]()+1)*(fabs(mid)+T(T(1000)*minPositive[T]())) {
		s.out.Status = StatusBadIntegrand
	}
}

// extrapolate runs the dqagse extrapolation branch; it returns true when the loop must stop.
func (s *run[T]) extrapolate(old Segment[T], mid, erro12 T) bool {
	w := s.work
	if w.Len() == 2 {
		s.erlarg, s.ertest = s.errsum, s.errbnd
		s.table.Append(s.area)
		return false
	}
	if s.noext {
		return false
	}
	s.erlarg -= old.Abserr
	if fabs(mid-old.A) > s.small {
		s.erlarg += erro12
	}
	if !s.extrap {
		if seg := w.segments[s.index]; fabs(seg.B-seg.A) > s.small {
			return false
		}
		s.extrap, s.rank = true, 1
	}
	if !s.ierro && s.erlarg > s.ertest && s.nextLarge() {
		return false
	}
	est := s.table.Push(s.area)
	s.ktmin++
	if s.ktmin > 5 && s.out.Abserr < T(0.001)*s.errsum {
		s.out.Status = StatusNoConvergence
	}
	if est.Abserr < s.out.Abserr {
		s.ktmin, s.out.Abserr, s.out.Value, s.correc = 0, est.Abserr, est.Value, s.erlarg
		s.ertest = s.opts.Tolerance(est.Value)
		if s.out.Abserr <= s.ertest {
			return true
		}
	}
	if s.table.Len() == 1 {
		s.noext = true
	}
	if s.out.Status == StatusNoConvergence {
		return true
	}
	s.index, _ = w.LargestError()
	s.rank, s.extrap, s.small, s.erlarg = 0, false, s.small*T(0.5), s.errsum
	return false
}

// nextLarge looks for the next ranked interval that is still large; it sets s.index when found.
func (s *run[T]) nextLarge() bool {
	n, upper := s.work.Len(), s.work.Len()
	if n > 2+s.work.Capacity()/2 {
		upper = s.work.Capacity() + 3 - n
	}
	for ; s.rank < upper; s.rank++ {
		s.index = s.order[s.rank]
		if seg := s.work.segments[s.index]; fabs(seg.B-seg.A) > s.small {
			return true
		}
	}
	return false
}

// finish chooses between the extrapolated and the direct sum, as dqagse labels 100 to 115.
func (s *run[T]) finish(positive bool, resabs T) {
	o, w := &s.out, s.work
	if s.direct || o.Abserr == maxValue[T]() {
		o.Value, _ = w.Sums()
		o.Abserr = s.errsum
	} else {
		if o.Status != StatusConverged || s.ierro {
			if s.ierro {
				o.Abserr += s.correc
			}
			if o.Status == StatusConverged {
				o.Status = StatusRoundoff
			}
			useDirect := o.Abserr > s.errsum
			if o.Value != 0 && s.area != 0 {
				useDirect = o.Abserr/fabs(o.Value) > s.errsum/fabs(s.area)
			}
			if useDirect {
				o.Value, _ = w.Sums()
				o.Abserr, s.direct = s.errsum, true
			} else if s.area == 0 {
				s.direct = true
			}
		}
		ratio := o.Value / s.area
		if o.Status != StatusEvaluationLimit && !s.direct && (positive || fmax(fabs(o.Value), fabs(s.area)) > T(0.01)*resabs) &&
			(ratio < T(0.01) || ratio > 100 || s.errsum > fabs(s.area)) {
			o.Status = StatusDivergent
		}
	}
	if o.Abserr < 0 {
		_, o.Abserr = w.Sums()
	}
	o.Steps = uint32(w.Len()) //nolint:gosec // The partition length is at most the workspace capacity.
}
