package quad_test

import (
	"errors"
	"fmt"
	"math"

	quad "ricemath.com/quad"
)

func ExampleGaussLegendre() {
	calls := 0
	value, err := quad.GaussLegendre(func(x float64) float64 {
		calls++
		return x * x * x * x * x
	}, 0, 1, 3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("gauss_legendre: %.12g evaluations %d\n", value, calls)
	// Output:
	// gauss_legendre: 0.166666666667 evaluations 3
}

func ExampleOouraSin() {
	// The integral of sin(x) / x from 0 to infinity is pi / 2.
	r, err := quad.OouraSin(func(x float64) float64 { return 1 / x }, 1, quad.DefaultOptions[float64]())
	if err != nil {
		panic(err)
	}
	fmt.Printf("ooura_sin: %.7f converged %t\n", r.Value, r.IsConverged())
	// Output:
	// ooura_sin: 1.5707963 converged true
}

func ExampleFilonSin() {
	// The integral of x sin(10 x) from 0 to 1 is sin(10) / 100 - cos(10) / 10.
	r, err := quad.FilonSin(func(x float64) float64 { return x }, 0, 1, 10, quad.DefaultOptions[float64]())
	if err != nil {
		panic(err)
	}
	fmt.Printf("filon_sin: %.10f converged %t\n", r.Value, r.IsConverged())
	// Output:
	// filon_sin: 0.0784669418 converged true
}

func ExampleQAG() {
	work := quad.NewWorkspace[float64](quad.DefaultCapacity)
	r, err := quad.QAG(func(x float64) float64 { return x * x }, 0, 1,
		quad.PairGk21, quad.DefaultOptions[float64](), work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("qag: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
	// Output:
	// qag: 0.333333333333 Converged evaluations 21 steps 1
}

func ExampleQAGS() {
	// docs:start
	work := quad.NewWorkspace[float64](quad.DefaultCapacity)
	r, err := quad.QAGS(func(x float64) float64 { return 1 / math.Sqrt(x) },
		0, 1, quad.DefaultOptions[float64](), work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("qags: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
	// docs:end

	// Output:
	// qags: 2 Converged evaluations 231 steps 6
}

func ExampleCauchyPV() {
	// docs:start
	work := quad.NewWorkspace[float64](quad.DefaultCapacity)
	r, err := quad.CauchyPV(func(float64) float64 { return 1 }, 0, 1, 0.25,
		quad.DefaultOptions[float64](), work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("cauchy_pv: %.9f %s\n", r.Value, r.Status)
	// docs:end

	// Output:
	// cauchy_pv: 1.098612289 Converged
}

func ExampleTanhSinh() {
	r, err := quad.TanhSinh(func(x float64) float64 { return x * x },
		0, 1, quad.DefaultOptions[float64]())
	if err != nil {
		panic(err)
	}
	fmt.Printf("tanh_sinh: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
	// Output:
	// tanh_sinh: 0.333333333333 Converged evaluations 71 steps 4
}

func ExampleSimpson() {
	samples := []float64{0, 1, 4, 9, 16}
	value, err := quad.Simpson(samples, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("simpson: %.12g samples %d\n", value, len(samples))
	// Output:
	// simpson: 21.3333333333 samples 5
}

func ExampleEpsilonTable() {
	table := quad.NewEpsilonTable[float64]()
	var sum float64
	var estimate quad.Extrapolation[float64]
	const terms = 20
	for i := range terms {
		term := 1 / float64(2*i+1)
		if i%2 != 0 {
			term = -term
		}
		sum += term
		estimate = table.Push(sum)
	}
	fmt.Printf("epsilon: %.12g error %.12g terms %d\n", estimate.Value, estimate.Abserr, terms)
	// Output:
	// epsilon: 0.785398163397 error 1.53987933516e-13 terms 20
}

func Example_errors() {
	// docs:start
	_, err := quad.GaussLegendre(func(float64) float64 { return math.NaN() }, 0, 1, 1)
	fmt.Printf("non-finite value: %t\n", errors.Is(err, quad.ErrNonFiniteValue))
	var detail *quad.NonFiniteValueError[float64]
	if errors.As(err, &detail) {
		fmt.Printf("x = %.12g, value = %.12g\n", detail.X, detail.Value)
		fmt.Printf("error: %s\n", detail)
	}
	// docs:end

	// Output:
	// non-finite value: true
	// x = 0.5, value = NaN
	// error: the integrand returned NaN at x = 0.5
}

func ExampleQAGP() {
	work := quad.NewWorkspace[float64](quad.DefaultCapacity)
	r, err := quad.QAGP(func(x float64) float64 { return math.Abs(x - 0.25) },
		0, 1, []float64{0.25}, quad.DefaultOptions[float64](), work)
	if err != nil {
		panic(err)
	}
	fmt.Printf("qagp: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
	// Output:
	// qagp: 0.3125 Converged evaluations 42 steps 2
}
