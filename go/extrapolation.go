package quad

// Extrapolation is a sequence estimate; Abserr equal to the largest value of T means unknown.
type Extrapolation[T Float] struct{ Value, Abserr T }

// EpsilonTable is the condensed epsilon table of QUADPACK dqelg; the zero value is empty.
type EpsilonTable[T Float] struct {
	epstab  [52]T
	res3la  [3]T
	n, nres int
}

// NewEpsilonTable returns an empty table.
func NewEpsilonTable[T Float]() *EpsilonTable[T] { return &EpsilonTable[T]{} }

// Len returns the current number of terms.
func (t *EpsilonTable[T]) Len() int { return t.n }

// IsEmpty reports whether the table has no terms.
func (t *EpsilonTable[T]) IsEmpty() bool { return t.n == 0 }

// Append stores a term without extrapolation; at 50 terms it drops the oldest two.
func (t *EpsilonTable[T]) Append(value T) {
	if t.n == 50 {
		copy(t.epstab[:48], t.epstab[2:50])
		t.n = 48
	}
	t.epstab[t.n] = value
	t.n++
}

// Push appends a term and performs one dqelg step; the first two errors are unknown.
func (t *EpsilonTable[T]) Push(value T) Extrapolation[T] {
	t.Append(value)
	t.nres++
	result, abserr, num := value, maxValue[T](), t.n
	done := func(r, e T) Extrapolation[T] { return Extrapolation[T]{r, fmax(e, T(T(5)*epsilon[T]())*fabs(r))} }
	if num < 3 {
		return done(result, abserr)
	}
	newelm := (num - 1) / 2
	result, abserr, converged := t.sweep(result, abserr, newelm)
	if t.n == 50 {
		t.n = 49
	}
	for i, ib := 0, 1-num%2; i <= newelm; i, ib = i+1, ib+2 {
		t.epstab[ib] = t.epstab[ib+2]
	}
	if num != t.n {
		copy(t.epstab[:t.n], t.epstab[num-t.n:])
	}
	if converged {
		return done(result, abserr)
	}
	if t.nres < 4 {
		t.res3la[t.nres-1], abserr = result, maxValue[T]()
	} else {
		abserr = fabs(result-t.res3la[2]) + fabs(result-t.res3la[1]) + fabs(result-t.res3la[0])
		t.res3la[0], t.res3la[1], t.res3la[2] = t.res3la[1], t.res3la[2], result
	}
	return done(result, abserr)
}

// sweep computes the new epsilon diagonal and reports whether the table converged directly.
func (t *EpsilonTable[T]) sweep(result, abserr T, newelm int) (T, T, bool) {
	k1, eps := t.n-1, epsilon[T]()
	t.epstab[t.n+1], t.epstab[t.n-1] = t.epstab[t.n-1], maxValue[T]()
	for i := 1; i <= newelm; i++ {
		e0, e1, e2, e3 := t.epstab[k1-2], t.epstab[k1-1], t.epstab[k1+2], t.epstab[k1]
		d2, d3, d1 := e2-e1, e1-e0, e1-e3
		err2, err3, err1 := fabs(d2), fabs(d3), fabs(d1)
		tol2, tol3, tol1 := fmax(fabs(e2), fabs(e1))*eps, fmax(fabs(e1), fabs(e0))*eps, fmax(fabs(e1), fabs(e3))*eps
		t.epstab[k1] = e1
		if err2 <= tol2 && err3 <= tol3 {
			t.n = i + i - 1
			return e2, err2 + err3, true
		}
		ss := (1/d1 + 1/d2) - 1/d3
		if err1 <= tol1 || err2 <= tol2 || err3 <= tol3 || fabs(ss*e1) <= T(0.0001) {
			t.n = i + i - 1
			break
		}
		res := e1 + 1/ss
		t.epstab[k1] = res
		k1 -= 2
		if e := err2 + fabs(res-e2) + err3; e <= abserr {
			abserr, result = e, res
		}
	}
	return result, abserr, false
}
