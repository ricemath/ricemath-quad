package quad_test

import (
	"errors"
	"fmt"
	"math"

	"github.com/ricemath/ricemath-quad-rust/go"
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
	// pending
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
	// pending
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
	// pending
}

func ExampleTanhSinh() {
	r, err := quad.TanhSinh(func(x float64) float64 { return x * x },
		0, 1, quad.DefaultOptions[float64]())
	if err != nil {
		panic(err)
	}
	fmt.Printf("tanh_sinh: %.12g %s evaluations %d steps %d\n", r.Value, r.Status, r.Evaluations, r.Steps)
	// Output:
	// pending
}

func ExampleSimpson() {
	samples := []float64{0, 1, 4, 9, 16}
	value, err := quad.Simpson(samples, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("simpson: %.12g samples %d\n", value, len(samples))
	// Output:
	// pending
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
	// pending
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
	// pending
}
