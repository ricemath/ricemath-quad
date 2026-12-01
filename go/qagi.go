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
	reskh := resk * T(0.5)
	resasc := T(table.WGK[7]) * fabs(fc-reskh)
	for j := range 7 {
		resasc = T(T(table.WGK[j])*(fabs(fv1[j]-reskh)+fabs(fv2[j]-reskh))) + resasc
	}
	resabs *= hlgth
	resasc *= hlgth
	calls := uint32(15)
	if inf == 2 {
		calls = 30
	}
	return RuleEstimate[T]{resk * hlgth, ruleError(fabs((resk-resg)*hlgth), resabs, resasc), resabs, resasc, calls}, nil
}
