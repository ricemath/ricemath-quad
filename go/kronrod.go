package quad

import "github.com/ricemath/ricemath-quad-rust/go/internal/generated"

// Pair selects a QUADPACK Gauss-Kronrod pair; values match RM_QUAD_PAIR_*.
type Pair int

// The six QUADPACK pairs, ordered by key.
const (
	PairGk15 Pair = iota + 1
	PairGk21
	PairGk31
	PairGk41
	PairGk51
	PairGk61
)

// AllPairs returns the pairs in QUADPACK key order.
func AllPairs() [6]Pair { return [6]Pair{PairGk15, PairGk21, PairGk31, PairGk41, PairGk51, PairGk61} }

// Key returns the QUADPACK key.
func (p Pair) Key() uint32 {
	if p < PairGk15 || p > PairGk61 {
		return 0
	}
	return uint32(p)
}

// GaussPoints returns the number of Gauss nodes.
func (p Pair) GaussPoints() uint32 {
	if p == PairGk15 {
		return 7
	}
	return 5 * p.Key()
}

// KronrodPoints returns the number of integrand evaluations.
func (p Pair) KronrodPoints() uint32 { return 2*p.GaussPoints() + 1 }

// Name returns the fixture name, or an empty string for an unknown pair.
func (p Pair) Name() string {
	if p < PairGk15 || p > PairGk61 {
		return ""
	}
	return [6]string{"gk15", "gk21", "gk31", "gk41", "gk51", "gk61"}[p-1]
}

// RuleEstimate contains the QUADPACK fixed-rule result and error statistics.
type RuleEstimate[T Float] struct {
	Result, Abserr, Resabs, Resasc T
	Evaluations                    uint32
}

// GaussKronrod integrates over finite limits; equal limits make no calls.
func GaussKronrod[T Float](f func(T) T, a, b T, pair Pair) (RuleEstimate[T], error) {
	if pair < PairGk15 || pair > PairGk61 {
		return RuleEstimate[T]{}, &InvalidInputError{"unknown Gauss-Kronrod pair"}
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return RuleEstimate[T]{}, err
	}
	if a == b {
		return RuleEstimate[T]{}, nil
	}
	return apply(f, a, b, pair)
}

// apply is the rule for adaptive callers with valid pair and finite a != b.
func apply[T Float](f func(T) T, a, b T, pair Pair) (RuleEstimate[T], error) {
	table := [6]generated.Pair{generated.GK15, generated.GK21, generated.GK31, generated.GK41, generated.GK51, generated.GK61}[pair-1]
	m := len(table.XGK)
	centr, hlgth := T(0.5)*(a+b), T(0.5)*(b-a)
	var fv1, fv2 [31]T
	fc, err := eval(f, centr)
	if err != nil {
		return RuleEstimate[T]{}, err
	}
	resg := T(0)
	if pair.GaussPoints()%2 == 1 {
		resg = T(table.WG[len(table.WG)-1]) * fc
	}
	resk := T(table.WGK[m-1]) * fc
	resabs := fabs(resk)
	for pass := 1; pass >= 0; pass-- {
		for j := pass; j < m-1; j += 2 {
			absc := hlgth * T(table.XGK[j])
			f1, e := eval(f, centr-absc)
			if e != nil {
				return RuleEstimate[T]{}, e
			}
			f2, e := eval(f, centr+absc)
			if e != nil {
				return RuleEstimate[T]{}, e
			}
			fv1[j], fv2[j] = f1, f2
			fsum := f1 + f2
			if pass == 1 {
				resg = T(T(table.WG[j/2])*fsum) + resg
			}
			resk = T(T(table.WGK[j])*fsum) + resk
			resabs = T(T(table.WGK[j])*(fabs(f1)+fabs(f2))) + resabs
		}
	}
	reskh := resk * T(0.5)
	resasc := T(table.WGK[m-1]) * fabs(fc-reskh)
	for j := 0; j < m-1; j++ {
		resasc = T(T(table.WGK[j])*(fabs(fv1[j]-reskh)+fabs(fv2[j]-reskh))) + resasc
	}
	result := resk * hlgth
	resabs *= fabs(hlgth)
	resasc *= fabs(hlgth)
	return RuleEstimate[T]{result, ruleError(fabs((resk-resg)*hlgth), resabs, resasc), resabs, resasc, pair.KronrodPoints()}, nil
}

func ruleError[T Float](abserr, resabs, resasc T) T {
	if resasc != 0 && abserr != 0 {
		abserr = resasc * fmin(T(1), powf(T(200)*abserr/resasc, T(1.5)))
	}
	epmach50 := epsilon[T]() * 50
	if resabs > minPositive[T]()/epmach50 {
		abserr = fmax(epmach50*resabs, abserr)
	}
	return abserr
}
