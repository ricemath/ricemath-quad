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

// Len returns the current number of terms, which Push can reduce.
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
	result, abserr := value, maxValue[T]()
	if t.n < 3 {
		return t.estimate(result, abserr)
	}
	num, newelm := t.n, (t.n-1)/2
	result, abserr, converged := t.sweep(result, abserr, newelm)
	if t.n == 50 {
		t.n = 49
	}
	ib := 0
	if num%2 == 0 {
		ib = 1
	}
	for range newelm + 1 {
		t.epstab[ib] = t.epstab[ib+2]
		ib += 2
	}
	if num != t.n {
		copy(t.epstab[:t.n], t.epstab[num-t.n:])
	}
	if converged {
		return t.estimate(result, abserr)
	}
	if t.nres < 4 {
		t.res3la[t.nres-1] = result
		abserr = maxValue[T]()
	} else {
		abserr = fabs(result-t.res3la[2]) + fabs(result-t.res3la[1]) + fabs(result-t.res3la[0])
		t.res3la[0], t.res3la[1], t.res3la[2] = t.res3la[1], t.res3la[2], result
	}
	return t.estimate(result, abserr)
}

// sweep computes the new epsilon diagonal and reports whether the table converged directly.
func (t *EpsilonTable[T]) sweep(result, abserr T, newelm int) (T, T, bool) {
	k1, eps := t.n-1, epsilon[T]()
	t.epstab[t.n+1] = t.epstab[t.n-1]
	t.epstab[t.n-1] = maxValue[T]()
	for i := 1; i <= newelm; i++ {
		k2, k3 := k1-1, k1-2
		res, e0, e1, e2 := t.epstab[k1+2], t.epstab[k3], t.epstab[k2], t.epstab[k1+2]
		e1abs := fabs(e1)
		delta2, delta3 := e2-e1, e1-e0
		err2, err3 := fabs(delta2), fabs(delta3)
		tol2, tol3 := fmax(fabs(e2), e1abs)*eps, fmax(e1abs, fabs(e0))*eps
		if err2 <= tol2 && err3 <= tol3 {
			t.epstab[k1] = e1
			t.n = i + i - 1
			return res, err2 + err3, true
		}
		e3 := t.epstab[k1]
		t.epstab[k1] = e1
		delta1 := e1 - e3
		err1 := fabs(delta1)
		tol1 := fmax(e1abs, fabs(e3)) * eps
		if err1 <= tol1 || err2 <= tol2 || err3 <= tol3 {
			t.n = i + i - 1
			break
		}
		ss := (1/delta1 + 1/delta2) - 1/delta3
		if fabs(ss*e1) <= T(0.0001) {
			t.n = i + i - 1
			break
		}
		res = e1 + 1/ss
		t.epstab[k1] = res
		k1 -= 2
		if e := err2 + fabs(res-e2) + err3; e <= abserr {
			abserr, result = e, res
		}
	}
	return result, abserr, false
}

func (t *EpsilonTable[T]) estimate(value, abserr T) Extrapolation[T] {
	return Extrapolation[T]{value, fmax(abserr, T(T(5)*epsilon[T]())*fabs(value))}
}
