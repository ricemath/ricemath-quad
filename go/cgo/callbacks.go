//go:build cgo

package quadcgo

import "C"

import "unsafe"

//export quadCallback
func quadCallback(x C.double, ctx unsafe.Pointer) C.double {
	return C.double(evaluate(float64(x), ctx))
}

//export quadCallbackF32
func quadCallbackF32(x C.float, ctx unsafe.Pointer) C.float {
	return C.float(evaluate(float32(x), ctx))
}
