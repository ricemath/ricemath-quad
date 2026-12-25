package quad

import "math"

// OouraSin integrates f(x) sin(omega x) from 0 to infinity with the double exponential rule of Ooura.
// omega must be finite and above 0. The error estimate is the difference of the last two levels.
func OouraSin[T Float](f func(T) T, omega T, opts Options[T]) (Integral[T], error) {
	return ooura(f, omega, opts, false)
}

// OouraCos integrates f(x) cos(omega x) from 0 to infinity with the double exponential rule of Ooura.
func OouraCos[T Float](f func(T) T, omega T, opts Options[T]) (Integral[T], error) {
	return ooura(f, omega, opts, true)
}

// oouraMap returns p(t), p'(t) and q(t) for t != 0; ok is false when the map under- or overflows.
func oouraMap[T Float](t, a, b T) (p, dp, q T, ok bool) {
	q = 2*t - a*expm1(-t) + b*expm1(t)
	e := -expm1(-q)
	limit := sqrt(sqrt(maxValue[T]()))
	if !finite(q) || !finite(e) || fabs(e) > limit || e == 0 {
		return 0, 0, 0, false
	}
	dq := 2 + a*exp(-t) + b*exp(t)
	p = t / e
	dp = (e - t*(1-e)*dq) / (e * e)
	return p, dp, q, finite(p) && finite(dp)
}

func ooura[T Float](f func(T) T, omega T, opts Options[T], cosine bool) (Integral[T], error) {
	r := Integral[T]{Abserr: maxValue[T](), Status: StatusEvaluationLimit}
	if err := opts.Validate(); err != nil {
		return r, err
	}
	if !finite(omega) || omega <= 0 {
		return r, &InvalidInputError{"omega must be finite and above 0"}
	}
	h := T(0.4)
	for {
		sum, used, hitLimit, err := oouraLevel(f, omega, opts, cosine, h, r.Evaluations)
		r.Evaluations += used
		if err != nil {
			return r, err
		}
		if hitLimit {
			return r, nil
		}
		value := sum * T(math.Pi) / omega
		if !finite(value) {
			r.Status = StatusBadIntegrand
			return r, nil
		}
		r.Abserr = maxValue[T]()
		if r.Steps != 0 {
			r.Abserr = fabs(value - r.Value)
		}
		r.Value = value
		r.Steps++
		if r.Abserr <= opts.Tolerance(value) {
			r.Status = StatusConverged
			return r, nil
		}
		if r.Steps >= 8 {
			r.Status = StatusNoConvergence
			return r, nil
		}
		h *= 0.5
	}
}

// oouraLevel sums the terms of one level with step h; the integral is the sum times pi / omega.
func oouraLevel[T Float](f func(T) T, omega T, opts Options[T], cosine bool, h T, before uint32) (sum T, used uint32, hitLimit bool, err error) {
	b := T(0.25)
	qMax := T(0.7)*T(mantissaDigits[T]()) + 3
	shift := T(0)
	if cosine {
		shift = 0.5
	}
	wh := omega * h
	m := T(math.Pi) / wh
	a := b / sqrt(1+ln(1+m)/(4*wh))
	c0 := 2 + a + b
	for _, side := range [2]int{1, -1} {
		n, small := 0, 0
		if side < 0 {
			n = -1
		}
		for {
			t := (T(n) + shift) * h
			var p, dp, q T
			ok := true
			if t == 0 {
				p, dp, q = 1/c0, (c0*c0-(b-a))/(2*c0*c0), 0
			} else {
				p, dp, q, ok = oouraMap(t, a, b)
			}
			if !ok || (side > 0 && q > qMax) {
				break
			}
			if before+used >= opts.MaxEvaluations {
				return sum, used, true, nil
			}
			x := m * p
			w := sin(omega * x)
			if cosine {
				w = cos(omega * x)
			}
			v, e := eval(f, x)
			if e != nil {
				return sum, used, false, e
			}
			term := v * w * dp
			used++
			sum += term
			if fabs(term) <= epsilon[T]()*fabs(sum) {
				small++
				if small >= 2 {
					break
				}
			} else {
				small = 0
			}
			n += side
		}
	}
	return sum, used, false, nil
}

func mantissaDigits[T Float]() int {
	if is32[T]() {
		return 24
	}
	return 53
}

// FilonSin integrates f(x) sin(omega x) over [a, b] with an adaptive Filon-type rule.
// The limits and omega must be finite; a > b gives the negative of the integral over [b, a].
func FilonSin[T Float](f func(T) T, a, b, omega T, opts Options[T]) (Integral[T], error) {
	return filon(f, a, b, omega, opts, false)
}

// FilonCos integrates f(x) cos(omega x) over [a, b] with an adaptive Filon-type rule.
func FilonCos[T Float](f func(T) T, a, b, omega T, opts Options[T]) (Integral[T], error) {
	return filon(f, a, b, omega, opts, true)
}

const filonDepth = 64

// filonMoments returns C_k and S_k, the integrals of x^k cos(theta x) and x^k sin(theta x) on [-1, 1].
func filonMoments[T Float](theta T) (c, s [5]T) {
	if fabs(theta) < 4 {
		for k := 0; k < 5; k++ {
			term := T(1)
			for m := 0; m < 60; m++ {
				if (k+m)%2 == 0 {
					integral := 2 / T(k+m+1)
					signed := term
					if (m/2)%2 != 0 {
						signed = -term
					}
					if m%2 == 0 {
						c[k] += signed * integral
					} else {
						s[k] += signed * integral
					}
				}
				term = term * theta / T(m+1)
			}
		}
		return c, s
	}
	sn, cs := sin(theta), cos(theta)
	var prevC, prevS T
	for k := 0; k < 5; k++ {
		if k == 0 {
			c[k] = 2 * sn / theta
		} else {
			ratio := T(k) / theta
			even := k%2 == 0
			sk, ck := T(0), T(0)
			if !even {
				sk = -2 * cs / theta
			} else {
				ck = 2 * sn / theta
			}
			s[k] = sk + ratio*prevC
			c[k] = ck - ratio*prevS
		}
		prevC, prevS = c[k], s[k]
	}
	return c, s
}

// mulLinear returns p * (s - root) for a polynomial of degree at most 3.
func mulLinear[T Float](p [5]T, root T) (out [5]T) {
	out[0] = -root * p[0]
	for i := range 4 {
		out[i+1] = p[i] - root*p[i+1]
	}
	return out
}

// filonCoefficients returns the monomial coefficients of the interpolant through the five nodes.
func filonCoefficients[T Float](y, nodes [5]T) (poly [5]T) {
	for j := range y {
		var basis [5]T
		basis[0] = y[j]
		for i := range nodes {
			if i != j {
				basis = mulLinear(basis, nodes[i])
				for k := range basis {
					basis[k] /= nodes[j] - nodes[i]
				}
			}
		}
		for k := range poly {
			poly[k] += basis[k]
		}
	}
	return poly
}

func filonPanel[T Float](f func(T) T, lo, hi, omega T, cosine bool, nodes [5]T) (T, error) {
	center, half := 0.5*(lo+hi), 0.5*(hi-lo)
	var y [5]T
	for i, s := range nodes {
		v, err := eval(f, center+half*s)
		if err != nil {
			return 0, err
		}
		y[i] = v
	}
	poly := filonCoefficients(y, nodes)
	c, s := filonMoments(omega * half)
	sc, cc := sin(omega*center), cos(omega*center)
	var sum T
	for k, p := range poly {
		if cosine {
			sum += p * (cc*c[k] - sc*s[k])
		} else {
			sum += p * (sc*c[k] + cc*s[k])
		}
	}
	return half * sum, nil
}

// orderLimits returns the limits in increasing order and the sign of the swap.
func orderLimits[T Float](a, b T) (lo, hi, sign T) {
	if a > b {
		return b, a, -1
	}
	return a, b, 1
}

// filonNodes returns the five Chebyshev-Lobatto nodes of a panel.
func filonNodes[T Float]() [5]T {
	root := T(math.Sqrt2 / 2)
	return [5]T{1, root, 0, -root, -1}
}

// filonPair evaluates the two half panels of [l, h].
func filonPair[T Float](f func(T) T, l, mid, h, omega T, cosine bool, nodes [5]T) (left, right T, err error) {
	if left, err = filonPanel(f, l, mid, omega, cosine, nodes); err != nil {
		return 0, 0, err
	}
	right, err = filonPanel(f, mid, h, omega, cosine, nodes)
	return left, right, err
}

type filonItem[T Float] struct{ lo, hi, est, err T }

// filonPendingErr adds the error estimates of the open panels to the finished error.
func filonPendingErr[T Float](done T, open []filonItem[T]) T {
	for _, p := range open {
		done += p.err
	}
	return done
}

func filonCheck[T Float](a, b, omega T, opts Options[T]) error {
	if err := opts.Validate(); err != nil {
		return err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return err
	}
	if !finite(omega) {
		return &InvalidInputError{"omega must be finite"}
	}
	return nil
}

func filon[T Float](f func(T) T, a, b, omega T, opts Options[T], cosine bool) (Integral[T], error) {
	r := Integral[T]{Status: StatusConverged}
	if err := filonCheck(a, b, omega, opts); err != nil {
		return r, err
	}
	if a == b {
		return r, nil
	}
	lo, hi, sign := orderLimits(a, b)
	nodes := filonNodes[T]()
	total := hi - lo
	first, err := filonPanel(f, lo, hi, omega, cosine, nodes)
	if err != nil {
		return r, err
	}
	r.Evaluations = 5
	var stack [filonDepth]filonItem[T]
	stack[0] = filonItem[T]{lo, hi, first, fabs(first)}
	top, done, doneErr, pending := 1, T(0), T(0), first
	for top > 0 {
		top--
		l, h, est := stack[top].lo, stack[top].hi, stack[top].est
		pending -= est
		if r.Evaluations+10 > opts.MaxEvaluations {
			top++
			pending += est
			r.Value, r.Abserr, r.Status = sign*(done+pending), filonPendingErr(doneErr, stack[:top]), StatusEvaluationLimit
			return r, nil
		}
		mid := 0.5 * (l + h)
		left, right, err := filonPair(f, l, mid, h, omega, cosine, nodes)
		if err != nil {
			return r, err
		}
		r.Evaluations += 10
		r.Steps++
		diff := fabs(left + right - est)
		share := opts.Tolerance(done+pending+left+right) * ((h - l) / total)
		tiny, full := mid <= l || mid >= h, top+2 > filonDepth
		if diff <= share || tiny || full {
			done += left + right
			doneErr += diff
			if full && diff > share {
				r.Status = StatusSubdivisionLimit
			}
		} else {
			stack[top] = filonItem[T]{l, mid, left, diff}
			stack[top+1] = filonItem[T]{mid, h, right, diff}
			top += 2
			pending += left + right
		}
	}
	r.Value, r.Abserr = sign*done, doneErr
	return r, nil
}
