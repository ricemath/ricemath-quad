package quad

// nest holds the shared state of the nested one-dimensional integrations.
type nest[T Float] struct {
	err    error
	evals  uint32
	abserr T
	status Status
}

func newNest[T Float]() *nest[T] { return &nest[T]{status: StatusConverged} }

// line is one inner line integral from lo to hi; on a fault it records the error and gives 0.
func (n *nest[T]) line(f func(T) T, lo, hi T, opts Options[T], work *Workspace[T]) T {
	if n.err != nil {
		return 0
	}
	if !finite(lo) || !finite(hi) {
		n.err = &InvalidInputError{"a limit that is a function of the outer variables is not finite"}
		return 0
	}
	r, err := QAG(f, lo, hi, PairGk21, opts, work)
	if err != nil {
		n.err = err
		return 0
	}
	n.evals += r.Evaluations
	if w := r.Abserr * fabs(hi-lo); w > n.abserr {
		n.abserr = w
	}
	if r.Status != StatusConverged && n.status == StatusConverged {
		n.status = r.Status
	}
	return r.Value
}

func nestOptions[T Float](o Options[T], span T, levels uint32) (inner, outer Options[T]) {
	share := T(10 * levels)
	inner = o
	inner.Epsabs = o.Epsabs / share / fmax(span, sqrt(minPositive[T]()))
	inner.Epsrel = fmax(o.Epsrel/share, 100*epsilon[T]())
	outer = o
	outer.Epsabs = o.Epsabs * 0.9
	outer.Epsrel = fmax(o.Epsrel*0.9, 100*epsilon[T]())
	return
}

func (n *nest[T]) finish(r Integral[T], err error) (Integral[T], error) {
	if err != nil {
		return r, err
	}
	if n.err != nil {
		return Integral[T]{}, n.err
	}
	status := r.Status
	if status == StatusConverged {
		status = n.status
	}
	return Integral[T]{Value: r.Value, Abserr: r.Abserr + n.abserr, Evaluations: n.evals, Steps: r.Steps, Status: status}, nil
}

func nestedLimits[T Float](a, b T) error {
	if !finite(a) || !finite(b) {
		return &InvalidInputError{"the limits must be finite"}
	}
	return nil
}

// Nested2 integrates f(x, y) for x from a to b and y from lower(x) to upper(x), with QAG (Gauss-Kronrod 21) on each level.
// outer and inner are the work memory of the two levels. MaxEvaluations limits each one-dimensional integration;
// Evaluations is the total number of calls of f.
func Nested2[T Float](f func(x, y T) T, a, b T, lower, upper func(x T) T, opts Options[T], outer, inner *Workspace[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if err := nestedLimits(a, b); err != nil {
		return Integral[T]{}, err
	}
	n := newNest[T]()
	io, oo := nestOptions(opts, fabs(b-a), 2)
	return n.finish(QAG(func(x T) T {
		return n.line(func(y T) T { return f(x, y) }, lower(x), upper(x), io, inner)
	}, a, b, PairGk21, oo, outer))
}

// Nested3 integrates f(x, y, z) with y between ylo(x) and yhi(x), and z between zlo(x, y) and zhi(x, y).
func Nested3[T Float](f func(x, y, z T) T, a, b T, ylo, yhi func(x T) T, zlo, zhi func(x, y T) T, opts Options[T], outer, middle, inner *Workspace[T]) (Integral[T], error) {
	if err := opts.Validate(); err != nil {
		return Integral[T]{}, err
	}
	if err := nestedLimits(a, b); err != nil {
		return Integral[T]{}, err
	}
	n := newNest[T]()
	io, oo := nestOptions(opts, fabs(b-a), 3)
	return n.finish(QAG(func(x T) T {
		lo, hi := ylo(x), yhi(x)
		return n.line(func(y T) T {
			return n.line(func(z T) T { return f(x, y, z) }, zlo(x, y), zhi(x, y), io, inner)
		}, lo, hi, io, middle)
	}, a, b, PairGk21, oo, outer))
}

func allFinite[T Float](v ...T) error {
	for _, x := range v {
		if !finite(x) {
			return &InvalidInputError{"a vertex coordinate is not finite"}
		}
	}
	return nil
}

func cubValue[T Float](x, v T) (T, error) {
	if !finite(v) {
		return 0, &NonFiniteValueError[T]{X: x, Value: v}
	}
	return v, nil
}

func triangleArea[T Float](v [3][2]T) T {
	d := (v[1][0]-v[0][0])*(v[2][1]-v[0][1]) - (v[2][0]-v[0][0])*(v[1][1]-v[0][1])
	return fabs(d) / 2
}

func tetraVolume[T Float](v [4][3]T) T {
	a := [3]T{v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]}
	b := [3]T{v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]}
	c := [3]T{v[3][0] - v[0][0], v[3][1] - v[0][1], v[3][2] - v[0][2]}
	det := a[0]*(b[1]*c[2]-b[2]*c[1]) - a[1]*(b[0]*c[2]-b[2]*c[0]) + a[2]*(b[0]*c[1]-b[1]*c[0])
	return fabs(det) / 6
}

func lin3[T Float](v [4][3]T, w [4]T) [3]T {
	var p [3]T
	for k := range p {
		p[k] = w[0]*v[0][k] + w[1]*v[1][k] + w[2]*v[2][k] + w[3]*v[3][k]
	}
	return p
}

// TriangleSym2 is the degree 2 rule on a triangle (three edge midpoints). v holds the vertices [x, y].
func TriangleSym2[T Float](f func(x, y T) T, v [3][2]T) (T, error) {
	if err := allFinite(v[0][0], v[0][1], v[1][0], v[1][1], v[2][0], v[2][1]); err != nil {
		return 0, err
	}
	area := triangleArea(v)
	var s T
	for _, pq := range [3][2]int{{0, 1}, {1, 2}, {0, 2}} {
		p, q := v[pq[0]], v[pq[1]]
		x, y := (p[0]+q[0])/2, (p[1]+q[1])/2
		val, err := cubValue(x, f(x, y))
		if err != nil {
			return 0, err
		}
		s += val
	}
	return area * s / 3, nil
}

// TetrahedronSym2 is the degree 2 rule on a tetrahedron (four points, equal weights).
func TetrahedronSym2[T Float](f func(x, y, z T) T, v [4][3]T) (T, error) {
	for _, p := range v {
		if err := allFinite(p[0], p[1], p[2]); err != nil {
			return 0, err
		}
	}
	vol := tetraVolume(v)
	s := (T(5) - sqrt(T(5))) / 20
	big := 1 - 3*s
	var sum T
	for hot := 0; hot < 4; hot++ {
		w := [4]T{s, s, s, s}
		w[hot] = big
		p := lin3(v, w)
		val, err := cubValue(p[0], f(p[0], p[1], p[2]))
		if err != nil {
			return 0, err
		}
		sum += val
	}
	return vol * sum / 4, nil
}

// collapse keeps the first error of a nested Gauss-Legendre rule.
type collapse[T Float] struct{ err error }

func (c *collapse[T]) keep(v T, err error) T {
	if err != nil {
		if c.err == nil {
			c.err = err
		}
		return 0
	}
	return v
}

// TriangleGauss is the Gauss-Legendre rule on a triangle (collapsed square), order points per direction.
func TriangleGauss[T Float](f func(x, y T) T, v [3][2]T, order uint32) (T, error) {
	if err := allFinite(v[0][0], v[0][1], v[1][0], v[1][1], v[2][0], v[2][1]); err != nil {
		return 0, err
	}
	det := triangleArea(v) * 2
	var c collapse[T]
	total, err := GaussLegendre(func(u T) T {
		w := 1 - u
		return c.keep(GaussLegendre(func(t T) T {
			s := t * w
			w3 := [3]T{1 - u - s, u, s}
			x := w3[0]*v[0][0] + w3[1]*v[1][0] + w3[2]*v[2][0]
			y := w3[0]*v[0][1] + w3[1]*v[1][1] + w3[2]*v[2][1]
			return c.keep(cubValue(x, f(x, y))) * w
		}, 0, 1, order))
	}, 0, 1, order)
	if c.err != nil {
		return 0, c.err
	}
	if err != nil {
		return 0, err
	}
	return total * det, nil
}

// TetrahedronGauss is the Gauss-Legendre rule on a tetrahedron (collapsed cube), order points per direction.
func TetrahedronGauss[T Float](f func(x, y, z T) T, v [4][3]T, order uint32) (T, error) {
	for _, p := range v {
		if err := allFinite(p[0], p[1], p[2]); err != nil {
			return 0, err
		}
	}
	det := tetraVolume(v) * 6
	var c collapse[T]
	total, err := GaussLegendre(func(u T) T {
		wu := 1 - u
		return c.keep(GaussLegendre(func(s0 T) T {
			s := s0 * wu
			wv := 1 - s0
			return c.keep(GaussLegendre(func(t0 T) T {
				t := t0 * wu * wv
				p := lin3(v, [4]T{1 - u - s - t, u, s, t})
				return c.keep(cubValue(p[0], f(p[0], p[1], p[2]))) * wu * wu * wv
			}, 0, 1, order))
		}, 0, 1, order))
	}, 0, 1, order)
	if c.err != nil {
		return 0, c.err
	}
	if err != nil {
		return 0, err
	}
	return total * det, nil
}
