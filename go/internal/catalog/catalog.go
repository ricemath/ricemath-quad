// Package catalog supplies the fixture integrands. Go math can differ from libm
// in the last bit; fixture tolerances include integrand float noise (nf), and
// the probe test measures the difference.
package catalog

import (
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-quad-rust/go/internal/fixture"
)

// Known reports whether family is one of the 25 fixture families.
func Known(family string) bool {
	return strings.Contains("|power|exp|runge|cos|xsin|lorentz|gpeak|xlog|chebw|sqrtends|logratio|sqrt1p|sinc|logabs|absk|invsqrtabs|step|gammaint|invsqrt1px|loglorentz|sech|alg2|alg4|expcos|bose|", "|"+family+"|") && family != ""
}

// F evaluates a known family with its fixture parameters in float64.
func F(family string, p []float64, x float64) float64 {
	switch family {
	case "power":
		return math.Pow(x, p[0])
	case "exp":
		return math.Exp(p[0] * x)
	case "runge":
		return 1 / (1 + float64(float64(p[0]*x)*x))
	case "cos":
		return math.Cos(p[0] * x)
	case "xsin":
		return x * math.Sin(p[0]*x)
	case "lorentz":
		return 1 / (float64((x-p[0])*(x-p[0])) + float64(p[1]*p[1]))
	case "gpeak":
		d := (x - p[0]) / p[1]
		return math.Exp(-(d * d))
	case "xlog":
		return math.Pow(x, p[0]) * math.Log(x)
	case "chebw":
		return 1 / math.Sqrt((1-x)*(1+x))
	case "sqrtends":
		return math.Sqrt(x * (1 - x))
	case "logratio":
		return math.Log(x) / (1 + x)
	case "sqrt1p":
		return math.Sqrt(1 + x)
	}
	return tail(family, p, x)
}

func tail(family string, p []float64, x float64) float64 {
	switch family {
	case "sinc":
		return math.Sin(x) / x
	case "logabs":
		return math.Log(math.Abs(x - p[0]))
	case "absk":
		return math.Abs(x - p[0])
	case "invsqrtabs":
		return 1 / math.Sqrt(math.Abs(x-p[0]))
	case "step":
		if x < p[0] {
			return 0
		}
		return 1
	case "gammaint":
		return math.Pow(x, p[0]) * math.Exp(-x)
	case "invsqrt1px":
		return 1 / ((1 + x) * math.Sqrt(x))
	case "loglorentz":
		return math.Log(x) / (1 + float64(x*x))
	case "sech":
		return 1 / math.Cosh(x)
	case "alg2":
		return 1 / ((1 + x) * (1 + x))
	case "alg4":
		return 1 / (1 + float64(float64(float64(x*x)*x)*x))
	case "expcos":
		return math.Exp(-x) * math.Cos(x)
	case "bose":
		return x / math.Expm1(x)
	default:
		return math.NaN()
	}
}

// Problem is one row of a problem fixture, including its reference integral.
type Problem struct {
	ID, Family, Class string
	Params            []float64
	A, B, O, L1, NF   float64
	Hard, EndsFinite  bool
}

// ReadProblems reads problem metadata with the shared fixture reader.
func ReadProblems(path string) ([]Problem, error) {
	table, err := fixture.Read(path)
	if err != nil {
		return nil, err
	}
	columns := "id family params a b class hard o o_dec l1 nf ends_finite probes"
	if strings.Join(table.Columns, " ") != columns {
		return nil, fmt.Errorf("invalid problem columns")
	}
	ps := make([]Problem, 0, len(table.Rows))
	for _, r := range table.Rows {
		if !Known(r[1]) {
			return nil, fmt.Errorf("unknown family %q", r[1])
		}
		params, err := fixture.Floats(r[2])
		if err != nil {
			return nil, err
		}
		p := Problem{ID: r[0], Family: r[1], Class: r[5], Params: params, Hard: r[6] == "1", EndsFinite: r[11] == "1"}
		for i, dst := range []*float64{&p.A, &p.B, &p.O, &p.L1, &p.NF} {
			v, ok, e := fixture.Float(r[[]int{3, 4, 7, 9, 10}[i]])
			if e != nil || !ok {
				return nil, fmt.Errorf("%s: invalid numeric field", p.ID)
			}
			*dst = v
		}
		ps = append(ps, p)
	}
	return ps, nil
}
