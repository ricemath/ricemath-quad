//go:build cgo

package quadcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_quad_capi.a -ldl -lpthread -lm
#include "ricemath_quad.h"
#include <string.h>
extern double quadCallback(double, void *);
extern float quadCallbackF32(float, void *);
typedef struct { double value, abserr, resabs, resasc, x, bad; uint32_t evaluations, steps; int32_t status, code; char reason[128]; } bridge_result;
#define DISPATCH(S, T, CALLBACK) static bridge_result dispatch##S(int op, void *ctx, T a, T b, uint32_t n, uint32_t limit, T ea, T er, uint32_t budget, const T *x, const T *y, size_t count) { \
 bridge_result r = {0}; rm_quad_error_detail d = {0}; rm_quad_integral##S i = {0}; rm_quad_rule##S k = {0}; rm_quad_extrapolation##S e = {0}; T v = 0; rm_quad_options##S o = {ea, er, budget}; \
 switch(op) { \
 case 0: r.code = rm_quad_gauss_legendre##S(CALLBACK, ctx, a, b, n, &v, &d); break; \
 case 1: r.code = rm_quad_gauss_kronrod##S(CALLBACK, ctx, a, b, n, &k, &d); v=k.result; r.abserr=k.abserr; r.resabs=k.resabs; r.resasc=k.resasc; r.evaluations=k.evaluations; break; \
 case 2: r.code = rm_quad_qag##S(CALLBACK, ctx, a, b, n, limit, &o, &i, &d); break; \
 case 3: r.code = rm_quad_qags##S(CALLBACK, ctx, a, b, limit, &o, &i, &d); break; \
 case 4: r.code = rm_quad_qagi##S(CALLBACK, ctx, a, b, limit, &o, &i, &d); break; \
 case 5: r.code = rm_quad_tanh_sinh##S(CALLBACK, ctx, a, b, &o, &i, &d); break; \
 case 6: r.code = rm_quad_exp_sinh##S(CALLBACK, ctx, a, b, &o, &i, &d); break; \
 case 7: r.code = rm_quad_sinh_sinh##S(CALLBACK, ctx, &o, &i, &d); break; \
 case 8: r.code = rm_quad_romberg##S(CALLBACK, ctx, a, b, &o, &i, &d); break; \
 case 9: r.code = rm_quad_adaptive_simpson##S(CALLBACK, ctx, a, b, &o, &i, &d); break; \
 case 10: r.code = rm_quad_trapezoid##S(y, count, a, &v, &d); break; \
 case 11: r.code = rm_quad_trapezoid_x##S(x, y, count, &v, &d); break; \
 case 12: r.code = rm_quad_simpson##S(y, count, a, &v, &d); break; \
 case 13: r.code = rm_quad_epsilon_limit##S(y, count, &e, &d); v=e.value; r.abserr=e.abserr; break; \
 } \
 if(op>=2 && op<=9) { v=i.value; r.abserr=i.abserr; r.evaluations=i.evaluations; r.steps=i.steps; r.status=i.status; } \
 r.value=v; r.x=d.expected_value; r.bad=d.found_value; memcpy(r.reason,d.reason,128); return r; \
}
DISPATCH(, double, quadCallback)
DISPATCH(_f32, float, quadCallbackF32)
*/
import "C"

import (
	"fmt"
	"math"
	"runtime/cgo"
	"unsafe"

	q "github.com/ricemath/ricemath-quad-rust/go"
)

func call[T q.Float](op int, f func(T) T, a, b T, n, limit uint32, o q.Options[T], x, y []T) (C.bridge_result, error) {
	var panicValue any
	h := cgo.NewHandle(func(x T) (value T) {
		defer func() {
			if v := recover(); v != nil {
				panicValue, value = v, T(math.NaN())
			}
		}()
		return f(x)
	})
	defer h.Delete()
	ctx, xp, yp := unsafe.Pointer(&h), unsafe.Pointer(unsafe.SliceData(x)), unsafe.Pointer(unsafe.SliceData(y))
	var r C.bridge_result
	count := C.size_t(len(y))
	if _, ok := any(a).(float32); ok {
		r = C.dispatch_f32(C.int(op), ctx, C.float(a), C.float(b), C.uint32_t(n), C.uint32_t(limit), C.float(o.Epsabs), C.float(o.Epsrel), C.uint32_t(o.MaxEvaluations), (*C.float)(xp), (*C.float)(yp), count)
	} else {
		r = C.dispatch(C.int(op), ctx, C.double(a), C.double(b), C.uint32_t(n), C.uint32_t(limit), C.double(o.Epsabs), C.double(o.Epsrel), C.uint32_t(o.MaxEvaluations), (*C.double)(xp), (*C.double)(yp), count)
	}
	if panicValue != nil {
		panic(panicValue)
	}
	switch r.code & 0xff {
	case C.RM_QUAD_OK:
		return r, nil
	case C.RM_QUAD_INVALID_INPUT:
		return r, &q.InvalidInputError{Reason: C.GoString(&r.reason[0])}
	case C.RM_QUAD_NON_FINITE_VALUE:
		return r, &q.NonFiniteValueError[T]{X: T(r.x), Value: T(r.bad)}
	default:
		return r, fmt.Errorf("quadcgo: %s (code %d)", C.GoString(C.rm_quad_code_name(r.code&0xff)), r.code)
	}
}

func integral[T q.Float](op int, f func(T) T, a, b T, n, limit uint32, o q.Options[T]) (q.Integral[T], error) {
	r, err := call(op, f, a, b, n, limit, o, nil, nil)
	return q.Integral[T]{Value: T(r.value), Abserr: T(r.abserr), Evaluations: uint32(r.evaluations), Steps: uint32(r.steps), Status: q.Status(r.status)}, err
}

func scalar[T q.Float](op int, f func(T) T, a, b T, n uint32, x, y []T) (T, error) {
	if op == 11 && len(x) != len(y) {
		return 0, &q.InvalidInputError{Reason: "coordinates and samples must have equal lengths"}
	}
	r, err := call(op, f, a, b, n, 0, q.Options[T]{}, x, y)
	return T(r.value), err
}

func kronrod[T q.Float](f func(T) T, a, b T, pair q.Pair) (q.RuleEstimate[T], error) {
	r, err := call(1, f, a, b, pair.Key(), 0, q.Options[T]{}, nil, nil)
	return q.RuleEstimate[T]{Result: T(r.value), Abserr: T(r.abserr), Resabs: T(r.resabs), Resasc: T(r.resasc), Evaluations: uint32(r.evaluations)}, err
}

func epsilon[T q.Float](terms []T) (q.Extrapolation[T], error) {
	r, err := call(13, nil, T(0), T(0), 0, 0, q.Options[T]{}, nil, terms)
	return q.Extrapolation[T]{Value: T(r.value), Abserr: T(r.abserr)}, err
}

// GaussLegendre applies the Rust Gauss-Legendre rule.
func GaussLegendre(f func(float64) float64, a, b float64, n uint32) (float64, error) {
	return scalar(0, f, a, b, n, nil, nil)
}

// GaussKronrod applies the Rust Gauss-Kronrod rule.
func GaussKronrod(f func(float64) float64, a, b float64, p q.Pair) (q.RuleEstimate[float64], error) {
	return kronrod(f, a, b, p)
}

// QAG integrates through Rust; limit must be 50, 200 or 1000.
func QAG(f func(float64) float64, a, b float64, p q.Pair, o q.Options[float64], l uint32) (q.Integral[float64], error) {
	return integral(2, f, a, b, p.Key(), l, o)
}

// QAGS integrates through Rust; limit must be 50, 200 or 1000.
func QAGS(f func(float64) float64, a, b float64, o q.Options[float64], l uint32) (q.Integral[float64], error) {
	return integral(3, f, a, b, 0, l, o)
}

// QAGI integrates through Rust; limit must be 50, 200 or 1000.
func QAGI(f func(float64) float64, a, b float64, o q.Options[float64], l uint32) (q.Integral[float64], error) {
	return integral(4, f, a, b, 0, l, o)
}

// TanhSinh integrates through Rust.
func TanhSinh(f func(float64) float64, a, b float64, o q.Options[float64]) (q.Integral[float64], error) {
	return integral(5, f, a, b, 0, 0, o)
}

// ExpSinh integrates through Rust.
func ExpSinh(f func(float64) float64, a, b float64, o q.Options[float64]) (q.Integral[float64], error) {
	return integral(6, f, a, b, 0, 0, o)
}

// SinhSinh integrates through Rust.
func SinhSinh(f func(float64) float64, o q.Options[float64]) (q.Integral[float64], error) {
	return integral(7, f, 0, 0, 0, 0, o)
}

// Romberg integrates through Rust.
func Romberg(f func(float64) float64, a, b float64, o q.Options[float64]) (q.Integral[float64], error) {
	return integral(8, f, a, b, 0, 0, o)
}

// AdaptiveSimpson integrates through Rust.
func AdaptiveSimpson(f func(float64) float64, a, b float64, o q.Options[float64]) (q.Integral[float64], error) {
	return integral(9, f, a, b, 0, 0, o)
}

// Trapezoid integrates sampled data through Rust.
func Trapezoid(y []float64, dx float64) (float64, error) {
	return scalar(10, nil, dx, float64(0), 0, nil, y)
}

// TrapezoidX integrates sampled data through Rust.
func TrapezoidX(x, y []float64) (float64, error) {
	return scalar(11, nil, float64(0), float64(0), 0, x, y)
}

// Simpson integrates sampled data through Rust.
func Simpson(y []float64, dx float64) (float64, error) {
	return scalar(12, nil, dx, float64(0), 0, nil, y)
}

// EpsilonLimit returns the Rust extrapolation after the last term.
func EpsilonLimit(terms []float64) (q.Extrapolation[float64], error) { return epsilon(terms) }

// GaussLegendreF32 applies the Rust Gauss-Legendre rule.
func GaussLegendreF32(f func(float32) float32, a, b float32, n uint32) (float32, error) {
	return scalar(0, f, a, b, n, nil, nil)
}

// GaussKronrodF32 applies the Rust Gauss-Kronrod rule.
func GaussKronrodF32(f func(float32) float32, a, b float32, p q.Pair) (q.RuleEstimate[float32], error) {
	return kronrod(f, a, b, p)
}

// QAGF32 integrates through Rust; limit must be 50, 200 or 1000.
func QAGF32(f func(float32) float32, a, b float32, p q.Pair, o q.Options[float32], l uint32) (q.Integral[float32], error) {
	return integral(2, f, a, b, p.Key(), l, o)
}

// QAGSF32 integrates through Rust; limit must be 50, 200 or 1000.
func QAGSF32(f func(float32) float32, a, b float32, o q.Options[float32], l uint32) (q.Integral[float32], error) {
	return integral(3, f, a, b, 0, l, o)
}

// QAGIF32 integrates through Rust; limit must be 50, 200 or 1000.
func QAGIF32(f func(float32) float32, a, b float32, o q.Options[float32], l uint32) (q.Integral[float32], error) {
	return integral(4, f, a, b, 0, l, o)
}

// TanhSinhF32 integrates through Rust.
func TanhSinhF32(f func(float32) float32, a, b float32, o q.Options[float32]) (q.Integral[float32], error) {
	return integral(5, f, a, b, 0, 0, o)
}

// ExpSinhF32 integrates through Rust.
func ExpSinhF32(f func(float32) float32, a, b float32, o q.Options[float32]) (q.Integral[float32], error) {
	return integral(6, f, a, b, 0, 0, o)
}

// SinhSinhF32 integrates through Rust.
func SinhSinhF32(f func(float32) float32, o q.Options[float32]) (q.Integral[float32], error) {
	return integral(7, f, 0, 0, 0, 0, o)
}

// RombergF32 integrates through Rust.
func RombergF32(f func(float32) float32, a, b float32, o q.Options[float32]) (q.Integral[float32], error) {
	return integral(8, f, a, b, 0, 0, o)
}

// AdaptiveSimpsonF32 integrates through Rust.
func AdaptiveSimpsonF32(f func(float32) float32, a, b float32, o q.Options[float32]) (q.Integral[float32], error) {
	return integral(9, f, a, b, 0, 0, o)
}

// TrapezoidF32 integrates sampled data through Rust.
func TrapezoidF32(y []float32, dx float32) (float32, error) {
	return scalar(10, nil, dx, float32(0), 0, nil, y)
}

// TrapezoidXF32 integrates sampled data through Rust.
func TrapezoidXF32(x, y []float32) (float32, error) {
	return scalar(11, nil, float32(0), float32(0), 0, x, y)
}

// SimpsonF32 integrates sampled data through Rust.
func SimpsonF32(y []float32, dx float32) (float32, error) {
	return scalar(12, nil, dx, float32(0), 0, nil, y)
}

// EpsilonLimitF32 returns the Rust extrapolation after the last term.
func EpsilonLimitF32(terms []float32) (q.Extrapolation[float32], error) { return epsilon(terms) }
