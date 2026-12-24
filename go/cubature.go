package quad

import "math"

// MaxDimension is the largest dimension of Cubature.
const MaxDimension = 8

// GenzMalikRule holds the radii and weights of the pair of degree 7 and 5 in Dimension dimensions.
type GenzMalikRule[T Float] struct {
	Dimension int
	A, B, C   T
	// W7 are the degree 7 weights: centre, a, b, pairs, vertices.
	W7 [5]T
	// W5 are the degree 5 weights: centre, a, b, pairs.
	W5 [4]T
}

func frac[T Float](p, q int) T { return T(p) / T(q) }

// NewGenzMalikRule gives the weights of the pair of degree 7 and 5 in n dimensions (2 to 8).
func NewGenzMalikRule[T Float](n int) (GenzMalikRule[T], error) {
	if n < 2 || n > MaxDimension {
		return GenzMalikRule[T]{}, &InvalidInputError{"the dimension must be 2 to 8"}
	}
	nn := T(n)
	vertices := T(uint32(1) << uint(n))
	one := T(1)
	a, b, c := frac[T](9, 70), frac[T](9, 10), frac[T](9, 19)
	four := T(4)
	np := four * (nn - one)
	v5 := one / (27 * c * c * c)
	w4 := (frac[T](1, 9) - one/(27*c)) / (four * b * b)
	r2 := frac[T](1, 3) - np*b*w4 - c*v5
	r4 := frac[T](1, 5) - np*b*b*w4 - c*c*v5
	det := a * b * (b - a)
	w2 := (r2*b*b - b*r4) / det / 2
	w3 := (a*r4 - a*a*r2) / det / 2
	w5v := v5 / vertices
	w1 := one - 2*nn*(w2+w3) - 2*nn*(nn-one)*w4 - vertices*w5v
	p4 := one / (36 * b * b)
	s2 := frac[T](1, 3) - np*b*p4
	s4 := frac[T](1, 5) - np*b*b*p4
	q2 := (s2*b*b - b*s4) / det / 2
	q3 := (a*s4 - a*a*s2) / det / 2
	q1 := one - 2*nn*(q2+q3) - 2*nn*(nn-one)*p4
	return GenzMalikRule[T]{
		Dimension: n, A: a, B: b, C: c,
		W7: [5]T{w1, w2, w3, w4, w5v}, W5: [4]T{q1, q2, q3, p4},
	}, nil
}

type axisKind int

const (
	axisFinite axisKind = iota
	axisUpper
	axisLower
	axisWhole
)

type cubArr[T Float] [MaxDimension]T

type cubMapping[T Float] struct {
	n     int
	kinds [MaxDimension]axisKind
	base  [MaxDimension]T
}

// eval gives the integrand at the parameter point t times the derivative of the mapping.
func (m *cubMapping[T]) eval(f func([]T) T, t *cubArr[T]) (T, error) {
	var x [MaxDimension]T
	jac := T(1)
	for i := 0; i < m.n; i++ {
		oneM := 1 - t[i]
		switch m.kinds[i] {
		case axisFinite:
			x[i] = t[i]
		case axisUpper:
			x[i] = m.base[i] + t[i]/oneM
			jac *= 1 / (oneM * oneM)
		case axisLower:
			x[i] = m.base[i] - t[i]/oneM
			jac *= 1 / (oneM * oneM)
		case axisWhole:
			d := oneM * (1 + t[i])
			x[i] = t[i] / d
			jac *= (1 + t[i]*t[i]) / (d * d)
		}
	}
	v := f(x[:m.n]) * jac
	if !finite(v) {
		return 0, &NonFiniteValueError[T]{X: x[0], Value: v}
	}
	return v, nil
}

func cubAxes[T Float](m *cubMapping[T], f func([]T) T, rule *GenzMalikRule[T], center, half, p *cubArr[T], fc T) (s2, s3 T, axis int, err error) {
	n := rule.Dimension
	r2, r3 := sqrt(rule.A), sqrt(rule.B)
	ratio := rule.B / rule.A
	best := T(-1)
	for i := 0; i < n; i++ {
		ci, hi := center[i], half[i]
		pair := func(r T) (T, error) {
			p[i] = ci + r*hi
			up, err := m.eval(f, p)
			if err != nil {
				return 0, err
			}
			p[i] = ci - r*hi
			dn, err := m.eval(f, p)
			if err != nil {
				return 0, err
			}
			p[i] = ci
			return up + dn, nil
		}
		f2, err := pair(r2)
		if err != nil {
			return 0, 0, 0, err
		}
		f3, err := pair(r3)
		if err != nil {
			return 0, 0, 0, err
		}
		s2 += f2
		s3 += f3
		diff := fabs((f3 - 2*fc) - ratio*(f2-2*fc))
		if diff > best {
			best = diff
			axis = i
		}
	}
	return s2, s3, axis, nil
}

func cubPairs[T Float](m *cubMapping[T], f func([]T) T, rule *GenzMalikRule[T], center, half, p *cubArr[T]) (s4 T, err error) {
	n := rule.Dimension
	r3 := sqrt(rule.B)
	signs := [2]T{1, -1}
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			for _, si := range signs {
				for _, sj := range signs {
					p[i] = center[i] + si*r3*half[i]
					p[j] = center[j] + sj*r3*half[j]
					v, err := m.eval(f, p)
					if err != nil {
						return 0, err
					}
					s4 += v
				}
			}
			p[i] = center[i]
			p[j] = center[j]
		}
	}
	return s4, nil
}

func cubCorners[T Float](m *cubMapping[T], f func([]T) T, rule *GenzMalikRule[T], center, half, p *cubArr[T]) (s5 T, err error) {
	n := rule.Dimension
	r5 := sqrt(rule.C)
	for mask := uint32(0); mask < uint32(1)<<uint(n); mask++ {
		for i := 0; i < n; i++ {
			s := T(-1)
			if (mask>>uint(i))&1 == 1 {
				s = 1
			}
			p[i] = center[i] + s*r5*half[i]
		}
		v, err := m.eval(f, p)
		if err != nil {
			return 0, err
		}
		s5 += v
	}
	return s5, nil
}

func cubApply[T Float](m *cubMapping[T], f func([]T) T, rule *GenzMalikRule[T], center, half *cubArr[T]) (value, errEst T, axis int, err error) {
	p := *center
	fc, err := m.eval(f, &p)
	if err != nil {
		return 0, 0, 0, err
	}
	s2, s3, axis, err := cubAxes(m, f, rule, center, half, &p, fc)
	if err != nil {
		return 0, 0, 0, err
	}
	s4, err := cubPairs(m, f, rule, center, half, &p)
	if err != nil {
		return 0, 0, 0, err
	}
	s5, err := cubCorners(m, f, rule, center, half, &p)
	if err != nil {
		return 0, 0, 0, err
	}
	vol := T(1)
	for i := 0; i < rule.Dimension; i++ {
		vol *= 2 * half[i]
	}
	w, q := rule.W7, rule.W5
	i7 := w[0]*fc + w[1]*s2 + w[2]*s3 + w[3]*s4 + w[4]*s5
	i5 := q[0]*fc + q[1]*s2 + q[2]*s3 + q[3]*s4
	return vol * i7, fabs(vol * (i7 - i5)), axis, nil
}

func cubPoints(n int) uint32 {
	var u uint32
	for i := 0; i < n; i++ {
		u++
	}
	return uint32(1)<<u + 2*u*u + 2*u + 1
}

func cubMappingFor[T Float](lower, upper []T) (m cubMapping[T], c, h cubArr[T], sign T, err error) {
	n := len(lower)
	if n != len(upper) || n < 2 || n > MaxDimension {
		return m, c, h, 0, &InvalidInputError{"lower and upper need the same length, 2 to 8"}
	}
	m.n = n
	sign = 1
	inf := T(math.Inf(1))
	for i := 0; i < n; i++ {
		lo, hi := lower[i], upper[i]
		if math.IsNaN(float64(lo)) || math.IsNaN(float64(hi)) ||
			lo == inf || hi == -inf {
			return m, c, h, 0, &InvalidInputError{"a limit is NaN, or a lower limit is +infinity, or an upper limit is -infinity"}
		}
		switch lf, hf := finite(lo), finite(hi); {
		case lf && hf:
			l, u := lo, hi
			if lo > hi {
				l, u = hi, lo
				sign = -sign
			}
			c[i] = (l + u) / 2
			h[i] = (u - l) / 2
		case lf:
			m.kinds[i], m.base[i] = axisUpper, lo
			c[i], h[i] = 0.5, 0.5
		case hf:
			m.kinds[i], m.base[i] = axisLower, hi
			c[i], h[i] = 0.5, 0.5
		default:
			m.kinds[i] = axisWhole
			c[i], h[i] = 0, 1
		}
	}
	return m, c, h, sign, nil
}

// BoxEstimate is the result of one application of the pair of degree 7 and 5 on one box.
type BoxEstimate[T Float] struct {
	Value       T      // degree 7 value
	Error       T      // |I7 - I5|
	Axis        int    // axis (0 based) with the largest fourth difference
	Evaluations uint32 // calls of the integrand
}

// GenzMalikBox applies the degree 7 rule (with the degree 5 rule for the error) once on a finite box of 2 to 8 dimensions.
func GenzMalikBox[T Float](f func([]T) T, lower, upper []T) (BoxEstimate[T], error) {
	for _, v := range append(append([]T{}, lower...), upper...) {
		if !finite(v) {
			return BoxEstimate[T]{}, &InvalidInputError{"the limits must be finite"}
		}
	}
	m, c, h, sign, err := cubMappingFor(lower, upper)
	if err != nil {
		return BoxEstimate[T]{}, err
	}
	rule, err := NewGenzMalikRule[T](len(lower))
	if err != nil {
		return BoxEstimate[T]{}, err
	}
	v, e, axis, err := cubApply(&m, f, &rule, &c, &h)
	if err != nil {
		return BoxEstimate[T]{}, err
	}
	return BoxEstimate[T]{Value: sign * v, Error: e, Axis: axis, Evaluations: cubPoints(len(lower))}, nil
}

type cubBox[T Float] struct {
	center, half cubArr[T]
	value, err   T
	axis         int
}

func cubTotals[T Float](boxes []cubBox[T]) (total, errSum T, worst int) {
	worstErr := T(-1)
	for k, b := range boxes {
		total += b.value
		errSum += b.err
		if b.err > worstErr {
			worstErr, worst = b.err, k
		}
	}
	return total, errSum, worst
}

func cubSplit[T Float](m *cubMapping[T], f func([]T) T, rule *GenzMalikRule[T], parent cubBox[T]) (lo, hi cubBox[T], err error) {
	k := parent.axis
	nh := parent.half[k] / 2
	lo, hi = parent, parent
	lo.half[k], hi.half[k] = nh, nh
	lo.center[k], hi.center[k] = parent.center[k]-nh, parent.center[k]+nh
	for _, child := range []*cubBox[T]{&lo, &hi} {
		child.value, child.err, child.axis, err = cubApply(m, f, rule, &child.center, &child.half)
		if err != nil {
			return lo, hi, err
		}
	}
	return lo, hi, nil
}

func cubCount(n int) uint32 {
	if n > math.MaxUint32 {
		return math.MaxUint32
	}
	return uint32(n & math.MaxUint32)
}

// Cubature integrates f over a box of 2 to 8 dimensions. maxBoxes is the largest number of boxes (at least 1).
// Limits may be infinite. Reversed limits give the negative.
func Cubature[T Float](f func([]T) T, lower, upper []T, opts Options[T], maxBoxes int) (Integral[T], error) {
	var r Integral[T]
	if err := opts.Validate(); err != nil {
		return r, err
	}
	m, c, h, sign, err := cubMappingFor(lower, upper)
	if err != nil {
		return r, err
	}
	n := len(lower)
	rule, err := NewGenzMalikRule[T](n)
	if err != nil {
		return r, err
	}
	if maxBoxes < 1 {
		return r, &InvalidInputError{"maxBoxes needs room for at least one box"}
	}
	per := cubPoints(n)
	if per > opts.MaxEvaluations {
		return r, &InvalidInputError{"max_evaluations is below one rule application"}
	}
	v, e, axis, err := cubApply(&m, f, &rule, &c, &h)
	if err != nil {
		return r, err
	}
	boxes := []cubBox[T]{{center: c, half: h, value: v, err: e, axis: axis}}
	evaluations := per
	var status Status
	for {
		total, errSum, worst := cubTotals(boxes)
		if errSum <= opts.Tolerance(total) {
			status = StatusConverged
			break
		}
		if len(boxes) == maxBoxes {
			status = StatusSubdivisionLimit
			break
		}
		if evaluations+2*per > opts.MaxEvaluations {
			status = StatusEvaluationLimit
			break
		}
		lo, hi, err := cubSplit(&m, f, &rule, boxes[worst])
		if err != nil {
			return r, err
		}
		evaluations += 2 * per
		boxes[worst] = lo
		boxes = append(boxes, hi)
	}
	total, errSum, _ := cubTotals(boxes)
	return Integral[T]{Value: sign * total, Abserr: errSum, Evaluations: evaluations, Steps: cubCount(len(boxes)), Status: status}, nil
}
