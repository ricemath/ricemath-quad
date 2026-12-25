package quad_test

import (
	"fmt"

	quad "ricemath.com/quad"
)

func ExampleTrapezoidXU() {
	x := []float64{0, 1, 3}
	y := []float64{1, 2, 4}
	uy := []float64{0.1, 0.1, 0.1}
	r, err := quad.TrapezoidXU(x, y, uy)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g\n", r.Value, r.Uncertainty)
	_, err = quad.SimpsonX([]float64{0, 1, 1}, []float64{1, 1, 1})
	fmt.Println(err)
	// Output:
	// 7.5 0.187083
	// invalid input: coordinates must rise strictly
}
