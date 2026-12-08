package quad

import "math"

// tail is an integrable endpoint power continued inside radius.
type tail[T Float] struct {
	radius, value, power T
}

func (t tail[T]) covers(distance T) bool { return distance < t.radius }

func (t tail[T]) term(distance, weight T) T {
	// value * (distance/radius)^power * weight, combined in logarithms.
	scaled := T(t.power*(ln(distance)-ln(t.radius))) + ln(weight)
	return t.value * exp(scaled)
}

func fitTail[T Float](f func(T) T, x, y, z, endpoint T) (tail[T], error) {
	value, err := eval(f, x)
	if err != nil {
		return tail[T]{}, err
	}
	outer, err := eval(f, y)
	if err != nil {
		return tail[T]{}, err
	}
	far, err := eval(f, z)
	if err != nil {
		return tail[T]{}, err
	}
	radius := fabs(x - endpoint)
	ratio := outer / value
	power := ln(ratio) / ln(fabs(y-endpoint)/radius)
	outerPower := ln(far/outer) / ln(T(2))
	limit := sqrt(epsilon[T]())
	stable := ratio > 0 && power < -limit && power > -1 && fabs(power-outerPower) <= T(64)*limit
	if !stable {
		return tail[T]{}, nil
	}
	return tail[T]{radius, value, power}, nil
}

// tanhNode returns abscissae, weight and distance to the nearer limit.
func tanhNode[T Float](lo, hi, half, pi, t T) (left, right, weight, distance T, ok bool) {
	q := exp(-pi * sinh(t))
	denominator := T(1) + q
	distance = half * ((q + q) / denominator)
	weight = half * ((pi + pi) * cosh(t) * q / (denominator * denominator))
	if distance == 0 || weight < minPositive[T]() {
		return 0, 0, 0, 0, false
	}
	return lo + distance, hi - distance, weight, distance, true
}

func tanhInside[T Float](x, lo, hi T) bool { return x > lo && x < hi }

func tanhAnchorOK[T Float](lo, hi, endpoint, x, y, z T) bool {
	open := tanhInside(x, lo, hi) && tanhInside(y, lo, hi) && tanhInside(z, lo, hi)
	return endpoint != 0 && open && x != y
}

func tanhAnchors[T Float](lo, hi, radius T) (anchors [2][3]T, probes uint32) {
	for i, endpoint := range [2]T{lo, hi} {
		sign := T(1)
		if i == 1 {
			sign = -1
		}
		x := T(sign*radius) + endpoint
		y := T(T(sign*radius)*T(2)) + endpoint
		z := T(T(2)*(y-endpoint)) + endpoint
		anchors[i] = [3]T{x, y, z}
		if tanhAnchorOK(lo, hi, endpoint, x, y, z) {
			probes += 3
		}
	}
	return anchors, probes
}

func tanhWalk[T Float](lo, hi, half, pi, step T, stride uint32, visit func(left, right, weight, distance T) bool) {
	for j := uint32(1); ; j += stride {
		left, right, weight, distance, ok := tanhNode(lo, hi, half, pi, T(j)*step)
		if !ok || !visit(left, right, weight, distance) {
			return
		}
	}
}

type tanhLevel[T Float] struct {
	lo, hi, half, pi, step T
	tails                  [2]tail[T]
	first                  bool
}

func (n tanhLevel[T]) stride() uint32 {
	if n.first {
		return 1
	}
	return 2
}

func (n tanhLevel[T]) affordable(budget uint32, center T, probes uint32) bool {
	need, ok := uint32(0), true
	if n.first {
		need = probes
		if tanhInside(center, n.lo, n.hi) {
			need++
		}
	}
	tanhWalk(n.lo, n.hi, n.half, n.pi, n.step, n.stride(), func(left, right, _, distance T) bool {
		if !n.tails[0].covers(distance) && tanhInside(left, n.lo, n.hi) {
			need++
		}
		if !n.tails[1].covers(distance) && tanhInside(right, n.lo, n.hi) {
			need++
		}
		ok = need <= budget
		return ok
	})
	return ok && need <= budget
}

func (n *tanhLevel[T]) fitAnchors(f func(T) T, anchors [2][3]T) (uint32, error) {
	var calls uint32
	for i, triple := range anchors {
		endpoint := n.hi
		if i == 0 {
			endpoint = n.lo
		}
		x, y, z := triple[0], triple[1], triple[2]
		if !tanhAnchorOK(n.lo, n.hi, endpoint, x, y, z) {
			continue
		}
		fitted, err := fitTail(f, x, y, z, endpoint)
		if err != nil {
			return calls, err
		}
		n.tails[i] = fitted
		calls += 3
	}
	return calls, nil
}

func (n tanhLevel[T]) add(f func(T) T, x, weight, distance T, model tail[T], sum T) (total T, counted bool, err error) {
	if model.covers(distance) {
		return T(model.term(distance, weight)) + sum, false, nil
	}
	if !tanhInside(x, n.lo, n.hi) {
		return sum, false, nil
	}
	v, err := eval(f, x)
	if err != nil {
		return sum, false, err
	}
	return T(v*weight) + sum, true, nil
}

func (n *tanhLevel[T]) sum(f func(T) T, center T, anchors [2][3]T) (sum T, calls uint32, err error) {
	if n.first {
		calls, err = n.fitAnchors(f, anchors)
		if err != nil {
			return 0, calls, err
		}
	}
	if n.first && tanhInside(center, n.lo, n.hi) {
		var v T
		v, err = eval(f, center)
		if err != nil {
			return 0, calls, err
		}
		sum = v * n.half * (n.pi * T(0.5))
		calls++
	}
	tanhWalk(n.lo, n.hi, n.half, n.pi, n.step, n.stride(), func(left, right, weight, distance T) bool {
		var counted bool
		sum, counted, err = n.add(f, left, weight, distance, n.tails[0], sum)
		if err != nil {
			return false
		}
		if counted {
			calls++
		}
		sum, counted, err = n.add(f, right, weight, distance, n.tails[1], sum)
		if counted {
			calls++
		}
		return err == nil
	})
	return sum, calls, err
}

// TanhSinh integrates f from a to b with the tanh-sinh double-exponential rule.
func TanhSinh[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return Integral[T]{}, err
	}
	r := Integral[T]{Abserr: maxValue[T](), Status: StatusEvaluationLimit}
	if a == b {
		return Integral[T]{}, nil
	}
	lo, hi, sign := a, b, T(1)
	if b < a {
		lo, hi, sign = b, a, -1
	}
	half := T(hi*T(0.5)) - T(lo*T(0.5))
	center := T(lo*T(0.5)) + T(hi*T(0.5))
	pi := T(math.Pi)
	anchors, probes := tanhAnchors(lo, hi, half*sqrt(epsilon[T]()))
	var tails [2]tail[T]
	step := T(1)
	for {
		first := r.Steps == 0
		level := tanhLevel[T]{lo, hi, half, pi, step, tails, first}
		if !level.affordable(opts.MaxEvaluations-r.Evaluations, center, probes) {
			return r, nil
		}
		total, calls, err := level.sum(f, center, anchors)
		if err != nil {
			return r, err
		}
		tails = level.tails
		value := total
		r.Abserr = maxValue[T]()
		if !first {
			value = T(T(r.Value*sign)*T(0.5)) + T(step*total)
			r.Abserr = fabs(T(value*sign) - r.Value)
		}
		r.Value, r.Evaluations, r.Steps = value*sign, r.Evaluations+calls, r.Steps+1
		if !first && r.Abserr <= opts.Tolerance(r.Value) {
			r.Status = StatusConverged
			return r, nil
		}
		step *= T(0.5)
	}
}
