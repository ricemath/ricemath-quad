//go:build cgo && ricemath_capi

package quadcgo

import "C"

import (
	"runtime/cgo"
	"unsafe"
)

//export quadCallback
func quadCallback(x C.double, ctx unsafe.Pointer) C.double {
	return C.double((*cgo.Handle)(ctx).Value().(func(float64) float64)(float64(x)))
}

//export quadCallbackF32
func quadCallbackF32(x C.float, ctx unsafe.Pointer) C.float {
	return C.float((*cgo.Handle)(ctx).Value().(func(float32) float32)(float32(x)))
}
