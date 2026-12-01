package quad

func validateSamples[T Float](values []T) error {
	if len(values) == 0 {
		return &InvalidInputError{"at least one sample is required"}
	}
	for _, v := range values {
		if !finite(v) {
			return &InvalidInputError{"samples and spacing must be finite"}
		}
	}
	return nil
}

// Trapezoid integrates finite, nonempty samples with any finite spacing.
func Trapezoid[T Float](y []T, dx T) (T, error) {
	if err := validateSamples(y); err != nil {
		return 0, err
	}
	if err := validateSamples([]T{dx}); err != nil {
		return 0, err
	}
	value := T(0)
	for i := 0; i+1 < len(y); i++ {
		value = T(T(dx*(y[i]+y[i+1]))*0.5) + value
	}
	return value, nil
}

// TrapezoidX integrates finite, nonempty samples in their supplied coordinate order.
func TrapezoidX[T Float](x, y []T) (T, error) {
	if len(x) != len(y) {
		return 0, &InvalidInputError{"coordinates and samples must have equal lengths"}
	}
	if err := validateSamples(x); err != nil {
		return 0, err
	}
	if err := validateSamples(y); err != nil {
		return 0, err
	}
	value := T(0)
	for i := 0; i+1 < len(y); i++ {
		value = T(T((x[i+1]-x[i])*(y[i]+y[i+1]))*0.5) + value
	}
	return value, nil
}

// Simpson uses Cartwright's even-count correction; two samples use Trapezoid.
func Simpson[T Float](y []T, dx T) (T, error) {
	if err := validateSamples(y); err != nil {
		return 0, err
	}
	if err := validateSamples([]T{dx}); err != nil {
		return 0, err
	}
	n := len(y)
	if n < 3 {
		return Trapezoid(y, dx)
	}
	sum := T(0)
	for i := 0; i < n-2; i += 2 {
		sum += (y[i] + T(4*y[i+1])) + y[i+2]
	}
	value := sum * (dx / 3)
	if n%2 == 0 {
		value += T(T(T(5*dx)/12)*y[n-1]) + T(T(T(2*dx)/3)*y[n-2]) - T(T(dx/12)*y[n-3])
	}
	return value, nil
}
