//go:build cgo

package quadcgo

/*
#include <stdint.h>
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	quad "github.com/ricemath/ricemath-quad-rust/go"
)

type callback[T quad.Float] struct {
	f          func(T) T
	panicValue any
	panicked   bool
}

func evaluate[T quad.Float](x T, ctx unsafe.Pointer) (value T) {
	state := (*(*cgo.Handle)(ctx)).Value().(*callback[T])
	if state.panicked {
		return T(math.NaN())
	}
	defer func() {
		if v := recover(); v != nil {
			state.panicValue, state.panicked, value = v, true, T(math.NaN())
		}
	}()
	return state.f(x)
}

//export quadCallback
func quadCallback(x C.double, ctx unsafe.Pointer) C.double {
	return C.double(evaluate(float64(x), ctx))
}

//export quadCallbackF32
func quadCallbackF32(x C.float, ctx unsafe.Pointer) C.float {
	return C.float(evaluate(float32(x), ctx))
}
