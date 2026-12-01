package quad

// simpsonPanel is one interval with reused endpoint and midpoint samples.
type simpsonPanel[T Float] struct {
	a, b, fa, fm, fb, value, tol T
	depth                        uint32
}

func simpsonValue[T Float](a, b, fa, fm, fb T) T {
	return ((b - a) / 6) * (T(fa+T(T(4)*fm)) + fb)
}

func mid[T Float](a, b T) T { return T(T(0.5)*a) + T(T(0.5)*b) }

func simpsonSplit[T Float](f func(T) T, p simpsonPanel[T]) (left, right simpsonPanel[T], err error) {
	m := mid(p.a, p.b)
	fl, err := eval(f, mid(p.a, m))
	if err != nil {
		return left, right, err
	}
	fr, err := eval(f, mid(m, p.b))
	if err != nil {
		return left, right, err
	}
	halfTol, depth := p.tol*T(0.5), p.depth+1
	left = simpsonPanel[T]{p.a, m, p.fa, fl, p.fm, simpsonValue(p.a, m, p.fa, fl, p.fm), halfTol, depth}
	right = simpsonPanel[T]{m, p.b, p.fm, fr, p.fb, simpsonValue(m, p.b, p.fm, fr, p.fb), halfTol, depth}
	return left, right, nil
}

func simpsonDelta[T Float](p, left, right simpsonPanel[T]) T {
	return T(left.value+right.value) - p.value
}

func simpsonAccept[T Float](p, left, right simpsonPanel[T]) bool {
	return fabs(simpsonDelta(p, left, right)) <= T(15)*p.tol || p.depth == 50
}

func simpsonStore[T Float](r Integral[T], p, left, right simpsonPanel[T]) Integral[T] {
	delta := simpsonDelta(p, left, right)
	r.Value = r.Value + (T(left.value+right.value) + (delta / 15))
	r.Abserr = r.Abserr + (fabs(delta) / 15)
	r.Steps++
	if p.depth == 50 {
		r.Status = StatusSubdivisionLimit
	}
	return r
}

func simpsonBudget[T Float](pending []simpsonPanel[T], current simpsonPanel[T], r, previous Integral[T], have bool) Integral[T] {
	if have {
		previous.Evaluations, previous.Status = r.Evaluations, StatusEvaluationLimit
		return previous
	}
	r.Value = r.Value + current.value
	for _, p := range pending {
		r.Value = r.Value + p.value
	}
	r.Abserr, r.Status = maxValue[T](), StatusEvaluationLimit
	return r
}

func simpsonRun[T Float](f func(T) T, opts Options[T], root simpsonPanel[T], r Integral[T]) (Integral[T], error) {
	var stack [50]simpsonPanel[T]
	pending, current, have := 0, root, false
	var previous Integral[T]
	for {
		if opts.MaxEvaluations-r.Evaluations < 2 {
			return simpsonBudget(stack[:pending], current, r, previous, have), nil
		}
		left, right, err := simpsonSplit(f, current)
		if err != nil {
			return r, err
		}
		r.Evaluations += 2
		if !simpsonAccept(current, left, right) {
			stack[pending] = right
			pending++
			current = left
			continue
		}
		r = simpsonStore(r, current, left, right)
		if pending == 0 {
			if r.Status != StatusConverged || r.Abserr <= opts.Tolerance(r.Value) {
				return r, nil
			}
			previous, have = r, true
			root.tol *= T(0.5)
			current = root
			r.Value, r.Abserr, r.Steps = 0, 0, 0
			continue
		}
		pending--
		current = stack[pending]
	}
}

// AdaptiveSimpson integrates f from a to b with adaptive Simpson rules.
func AdaptiveSimpson[T Float](f func(T) T, a, b T, opts Options[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return Integral[T]{}, err
	}
	if a == b {
		return Integral[T]{}, nil
	}
	if opts.MaxEvaluations < 3 {
		return Integral[T]{Abserr: maxValue[T](), Status: StatusEvaluationLimit}, nil
	}
	fa, err := eval(f, a)
	if err != nil {
		return Integral[T]{}, err
	}
	fb, err := eval(f, b)
	if err != nil {
		return Integral[T]{}, err
	}
	fm, err := eval(f, mid(a, b))
	if err != nil {
		return Integral[T]{}, err
	}
	root := simpsonPanel[T]{a, b, fa, fm, fb, simpsonValue(a, b, fa, fm, fb), 0, 1}
	root.tol = opts.Tolerance(root.value)
	return simpsonRun(f, opts, root, Integral[T]{Evaluations: 3})
}
