package quad

// Uncertain holds a value and its standard uncertainty.
type Uncertain[T Float] struct {
	Value       T
	Uncertainty T
}

func badSampled(reason string) error { return &InvalidInputError{reason} }

func checkX[T Float](x []T) error {
	if len(x) < 2 {
		return badSampled("at least two coordinates are required")
	}
	for _, v := range x {
		if !finite(v) {
			return badSampled("coordinates must be finite")
		}
	}
	for i := 1; i < len(x); i++ {
		if x[i] <= x[i-1] {
			return badSampled("coordinates must rise strictly")
		}
	}
	return nil
}

func checkLen(a, b int) error {
	if a != b {
		return badSampled("slices must have the lengths that the call requires")
	}
	return nil
}

func checkSamples[T Float](y []T) error {
	for _, v := range y {
		if !finite(v) {
			return badSampled("samples must be finite")
		}
	}
	return nil
}

func checkUnc[T Float](u []T) error {
	for _, v := range u {
		if !finite(v) || v < 0 {
			return badSampled("uncertainties must be finite and not negative")
		}
	}
	return nil
}

func firstErr(errs ...error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

func trapWeight[T Float](x []T, i int) T {
	var left, right T
	if i > 0 {
		left = x[i] - x[i-1]
	}
	if i+1 < len(x) {
		right = x[i+1] - x[i]
	}
	return (left + right) * 0.5
}

func headWeights[T Float](h0, h1 T) [3]T {
	s := h0 + h1
	k := h0 / 6
	return [3]T{
		k * ((2*h0 + 3*h1) / s),
		k * ((h0 + 3*h1) / h1),
		k * (0 - h0*h0/(h1*s)),
	}
}

func tailWeights[T Float](h0, h1 T) [3]T {
	s := h0 + h1
	k := h1 / 6
	return [3]T{
		k * (0 - h1*h1/(h0*s)),
		k * ((h1 + 3*h0) / h0),
		k * ((2*h1 + 3*h0) / s),
	}
}

func pairWeights[T Float](h0, h1 T) [3]T {
	s := h0 + h1
	k := s / 6
	return [3]T{
		k * (2 - h1/h0),
		k * (s * s / (h0 * h1)),
		k * (2 - h0/h1),
	}
}

func dot3[T Float](w [3]T, y []T, first int) T {
	var acc T
	for k := 0; k < 3 && first+k < len(y); k++ {
		acc += w[k] * y[first+k]
	}
	return acc
}

// WeightsTrapezoidX writes the weight of each sample in the trapezoid area to out.
func WeightsTrapezoidX[T Float](x, out []T) error {
	if err := firstErr(checkX(x), checkLen(len(x), len(out))); err != nil {
		return err
	}
	for i := range out {
		out[i] = trapWeight(x, i)
	}
	return nil
}

// CumulativeTrapezoidX writes the running trapezoid area at uneven positions to out.
func CumulativeTrapezoidX[T Float](x, y, out []T) error {
	if err := firstErr(checkX(x), checkLen(len(x), len(y)), checkLen(len(x), len(out)), checkSamples(y)); err != nil {
		return err
	}
	var acc T
	out[0] = acc
	for i := 1; i < len(x); i++ {
		acc += (x[i] - x[i-1]) * (y[i-1] + y[i]) * 0.5
		out[i] = acc
	}
	return nil
}

// CumulativeTrapezoid writes the running trapezoid area at spacing dx to out.
func CumulativeTrapezoid[T Float](y []T, dx T, out []T) error {
	if err := firstErr(validateSamples(y), validateSamples([]T{dx}), checkLen(len(y), len(out))); err != nil {
		return err
	}
	var acc T
	out[0] = acc
	for i := 1; i < len(y); i++ {
		acc += dx * (y[i-1] + y[i]) * 0.5
		out[i] = acc
	}
	return nil
}

// WeightsSimpsonX writes the weight of each sample in the Simpson area at uneven positions to out.
func WeightsSimpsonX[T Float](x, out []T) error {
	if err := firstErr(checkX(x), checkLen(len(x), len(out))); err != nil {
		return err
	}
	n := len(x)
	for i := range out {
		out[i] = 0
	}
	if n == 2 {
		return WeightsTrapezoidX(x, out)
	}
	intervals := n - 1
	for p := 0; p < intervals/2; p++ {
		i := 2 * p
		w := pairWeights(x[i+1]-x[i], x[i+2]-x[i+1])
		for k, wk := range w {
			out[i+k] += wk
		}
	}
	if intervals%2 == 1 {
		w := tailWeights(x[n-2]-x[n-3], x[n-1]-x[n-2])
		for k, wk := range w {
			out[n-3+k] += wk
		}
	}
	return nil
}

// SimpsonX integrates samples at uneven positions with Simpson pairs and a three-point last strip.
func SimpsonX[T Float](x, y []T) (T, error) {
	if err := firstErr(checkX(x), checkLen(len(x), len(y)), checkSamples(y)); err != nil {
		return 0, err
	}
	n := len(x)
	if n == 2 {
		return (x[1] - x[0]) * (y[0] + y[1]) * 0.5, nil
	}
	intervals := n - 1
	var sum T
	for p := 0; p < intervals/2; p++ {
		i := 2 * p
		sum += dot3(pairWeights(x[i+1]-x[i], x[i+2]-x[i+1]), y, i)
	}
	if intervals%2 == 1 {
		sum += dot3(tailWeights(x[n-2]-x[n-3], x[n-1]-x[n-2]), y, n-3)
	}
	return sum, nil
}

// CumulativeSimpsonX writes the running Simpson-type area at uneven positions to out.
func CumulativeSimpsonX[T Float](x, y, out []T) error {
	if err := firstErr(checkX(x), checkLen(len(x), len(y)), checkLen(len(x), len(out)), checkSamples(y)); err != nil {
		return err
	}
	n := len(x)
	var acc T
	out[0] = acc
	for i := 0; i < n-1; i++ {
		switch {
		case n == 2:
			acc += (x[1] - x[0]) * (y[0] + y[1]) * 0.5
		case i == 0:
			acc += dot3(headWeights(x[1]-x[0], x[2]-x[1]), y, 0)
		default:
			acc += dot3(tailWeights(x[i]-x[i-1], x[i+1]-x[i]), y, i-1)
		}
		out[i+1] = acc
	}
	return nil
}

// WeightsBetween writes the trapezoid weights for the limits a and b to out.
func WeightsBetween[T Float](x []T, a, b T, out []T) error {
	if err := firstErr(checkX(x), checkLen(len(x), len(out))); err != nil {
		return err
	}
	n := len(x)
	if !finite(a) || !finite(b) || a >= b || a < x[0] || b > x[n-1] {
		return badSampled("limits must satisfy x[0] <= a < b <= x[n-1]")
	}
	for i := range out {
		out[i] = 0
	}
	for i := 0; i < n-1; i++ {
		xi, xn := x[i], x[i+1]
		lo := fmax(a, xi)
		hi := fmin(b, xn)
		if lo < hi {
			h := xn - xi
			sLo := (lo - xi) / h
			sHi := (hi - xi) / h
			halfW := (hi - lo) * 0.5
			out[i] += halfW * ((1 - sLo) + (1 - sHi))
			out[i+1] += halfW * (sLo + sHi)
		}
	}
	return nil
}

func weighted[T Float](w, y, u []T) Uncertain[T] {
	var value, variance T
	for i := range w {
		value += w[i] * y[i]
		t := w[i] * u[i]
		variance += t * t
	}
	return Uncertain[T]{value, sqrt(variance)}
}

// TrapezoidXU gives the trapezoid area and its exact uncertainty from uncertain values.
func TrapezoidXU[T Float](x, y, uY []T) (Uncertain[T], error) {
	if err := firstErr(checkX(x), checkLen(len(x), len(y)), checkLen(len(x), len(uY)), checkSamples(y), checkUnc(uY)); err != nil {
		return Uncertain[T]{}, err
	}
	var value, variance T
	for i := range x {
		w := trapWeight(x, i)
		value += w * y[i]
		t := w * uY[i]
		variance += t * t
	}
	return Uncertain[T]{value, sqrt(variance)}, nil
}

// SimpsonXU gives the Simpson area and its uncertainty; work holds the weights and has len(x) elements.
func SimpsonXU[T Float](x, y, uY, work []T) (Uncertain[T], error) {
	if err := firstErr(checkLen(len(x), len(y)), checkLen(len(x), len(uY)), checkSamples(y), checkUnc(uY), WeightsSimpsonX(x, work)); err != nil {
		return Uncertain[T]{}, err
	}
	return weighted(work, y, uY), nil
}

// IntegralUCov gives the sum of weight times value and its uncertainty from a full covariance matrix (row-major n by n).
func IntegralUCov[T Float](weights, y, cov []T) (Uncertain[T], error) {
	n := len(weights)
	if err := firstErr(checkLen(n, len(y)), checkLen(n*n, len(cov)), checkSamples(y), checkSamples(weights), checkSamples(cov)); err != nil {
		return Uncertain[T]{}, err
	}
	var value, variance, scale T
	for i := 0; i < n; i++ {
		if cov[i*n+i] < 0 {
			return Uncertain[T]{}, badSampled("covariance diagonal must not be negative")
		}
		value += weights[i] * y[i]
		var row T
		for j := 0; j < n; j++ {
			row += cov[i*n+j] * weights[j]
			scale += fabs(weights[i] * cov[i*n+j] * weights[j])
		}
		variance += weights[i] * row
	}
	if variance < 0 {
		tol := scale * epsilon[T]() * 8 * T(n)
		if fabs(variance) > tol {
			return Uncertain[T]{}, badSampled("covariance matrix is not positive semidefinite")
		}
		variance = 0
	}
	return Uncertain[T]{value, sqrt(variance)}, nil
}

// IntegralUWithCommon adds a fully shared uncertainty uCommon to independent value uncertainties.
func IntegralUWithCommon[T Float](weights, y, uY []T, uCommon T) (Uncertain[T], error) {
	if err := firstErr(checkLen(len(weights), len(y)), checkLen(len(weights), len(uY)), checkSamples(weights), checkSamples(y), checkUnc(uY), checkUnc([]T{uCommon})); err != nil {
		return Uncertain[T]{}, err
	}
	r := weighted(weights, y, uY)
	var sw T
	for _, w := range weights {
		sw += w
	}
	c := uCommon * sw
	return Uncertain[T]{r.Value, sqrt(r.Uncertainty*r.Uncertainty + c*c)}, nil
}

// TrapezoidXYU gives the trapezoid area and its uncertainty when positions and values are uncertain.
func TrapezoidXYU[T Float](x, uX, y, uY []T) (Uncertain[T], error) {
	if err := firstErr(checkX(x), checkLen(len(x), len(uX)), checkLen(len(x), len(y)), checkLen(len(x), len(uY)), checkSamples(y), checkUnc(uX), checkUnc(uY)); err != nil {
		return Uncertain[T]{}, err
	}
	n := len(x)
	var value, variance T
	for i := 0; i < n; i++ {
		w := trapWeight(x, i)
		value += w * y[i]
		var d T
		switch {
		case i == 0:
			d = 0 - (y[0]+y[1])*0.5
		case i == n-1:
			d = (y[n-2] + y[n-1]) * 0.5
		default:
			d = (y[i-1] - y[i+1]) * 0.5
		}
		a, b := w*uY[i], d*uX[i]
		variance += a*a + b*b
	}
	return Uncertain[T]{value, sqrt(variance)}, nil
}

// PeakAreaWithBaseline gives the area of a peak above a straight baseline and its uncertainty.
func PeakAreaWithBaseline[T Float](x, y, uY []T, iStart, iEnd, nBase int) (Uncertain[T], error) {
	if err := firstErr(checkX(x), checkLen(len(x), len(y)), checkLen(len(x), len(uY)), checkSamples(y), checkUnc(uY)); err != nil {
		return Uncertain[T]{}, err
	}
	n := len(x)
	if nBase <= 0 || iStart < 0 || iStart >= iEnd || iEnd >= n || iStart+1 < nBase || iEnd+nBase > n {
		return Uncertain[T]{}, badSampled("indices or baseline window out of range")
	}
	nb := T(nBase)
	first := iStart + 1 - nBase
	last := iEnd + nBase - 1
	var xa, xb T
	for k := 0; k < nBase; k++ {
		xa += x[first+k]
		xb += x[iEnd+k]
	}
	xa /= nb
	xb /= nb
	xs, xe := x[iStart], x[iEnd]
	width := xe - xs
	c := ((xs+xe)*0.5 - xa) / (xb - xa)
	gStart := width * (1 - c) / nb
	gEnd := width * c / nb
	var value, variance T
	for i := first; i <= last; i++ {
		var left, right T
		if i > iStart && i <= iEnd {
			left = x[i] - x[i-1]
		}
		if i >= iStart && i < iEnd {
			right = x[i+1] - x[i]
		}
		w := (left + right) * 0.5
		if i <= iStart {
			w -= gStart
		}
		if i >= iEnd {
			w -= gEnd
		}
		value += w * y[i]
		t := w * uY[i]
		variance += t * t
	}
	return Uncertain[T]{value, sqrt(variance)}, nil
}
