//! Scalar lane operations; arithmetic order matches the scalar rules.
use crate::Float;
pub(crate) fn gl_nodes<T: Float>(centr: &[T], hlgth: &[T], x: T, minus: &mut [T], plus: &mut [T]) {
    for (((&c, &h), m), p) in centr.iter().zip(hlgth).zip(minus).zip(plus) {
        let absc = h * x;
        *m = c - absc;
        *p = c + absc;
    }
}
pub(crate) fn gl_add_pair<T: Float>(sum: &mut [T], w: T, f1: &[T], f2: &[T]) {
    for ((s, &a), &b) in sum.iter_mut().zip(f1).zip(f2) {
        *s += w * (a + b);
    }
}
pub(crate) fn gl_add_centre<T: Float>(sum: &mut [T], w: T, fc: &[T]) {
    for (s, &v) in sum.iter_mut().zip(fc) {
        *s += w * v;
    }
}
pub(crate) fn trapezoid_add<T: Float>(value: &mut [T], dx: &[T], y0: &[T], y1: &[T]) {
    for (((v, &d), &a), &b) in value.iter_mut().zip(dx).zip(y0).zip(y1) {
        *v += d * (a + b) * T::HALF;
    }
}
pub(crate) fn simpson_add<T: Float>(sum: &mut [T], y0: &[T], y1: &[T], y2: &[T]) {
    for (((s, &a), &b), &c) in sum.iter_mut().zip(y0).zip(y1).zip(y2) {
        *s += (a + T::from_u32(4) * b) + c;
    }
}
