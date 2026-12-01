package quad

import "github.com/ricemath/ricemath-quad-rust/go/internal/generated"

// GaussLegendreOrders returns a copy of the 27 supported orders.
func GaussLegendreOrders() []uint32 { return append([]uint32(nil), generated.GLOrders...) }

// GaussLegendre integrates f on [a,b] with n points, exactly through degree 2n-1.
// Reversed limits negate the result; equal finite limits make no calls to f.
func GaussLegendre[T Float](f func(T) T, a, b T, n uint32) (T, error) {
	xs, ws, ok := generated.GaussLegendre(n)
	if !ok {
		return 0, &InvalidInputError{"no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)"}
	}
	if err := checkFiniteLimits(a, b); err != nil {
		return 0, err
	}
	if a == b {
		return 0, nil
	}
	centr, hlgth := T(0.5)*(a+b), T(0.5)*(b-a)
	sum := T(0)
	for i, x := range xs {
		w := T(ws[i])
		if x == 0 {
			value, err := eval(f, centr)
			if err != nil {
				return 0, err
			}
			sum = T(w*value) + sum
		} else {
			absc := hlgth * T(x)
			f1, err := eval(f, centr-absc)
			if err != nil {
				return 0, err
			}
			f2, err := eval(f, centr+absc)
			if err != nil {
				return 0, err
			}
			sum = T(w*(f1+f2)) + sum
		}
	}
	return sum * hlgth, nil
}
