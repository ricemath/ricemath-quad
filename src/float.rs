#![expect(
    trivial_numeric_casts,
    clippy::return_self_not_must_use,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_lossless,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! The float trait of the crate: the constants and operations that the rules need, for `f32`
//! and `f64`.
//!
//! Design point Q1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `exp`, `exp_m1`, `ln`,
//! `ln_1p`, `powf`, `sin`, `cos`, `sinh`, `cosh`, `tanh`) goes through the crate `libm`, so a
//! rule gives the same bits on every platform. `abs`, `min`, `max`, `floor`, `ceil` and
//! `copysign` are exact.

use core::fmt::{Debug, Display};
use core::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

mod private {
    #[rustfmt::skip]
    pub trait Sealed: Sized {
        fn gl_nodes(centr: &[Self], hlgth: &[Self], x: Self, minus: &mut [Self], plus: &mut [Self]);
        fn gl_add_pair(sum: &mut [Self], w: Self, f1: &[Self], f2: &[Self]);
        fn gl_add_centre(sum: &mut [Self], w: Self, fc: &[Self]);
        fn trapezoid_add(value: &mut [Self], dx: &[Self], y0: &[Self], y1: &[Self]);
        fn simpson_add(sum: &mut [Self], y0: &[Self], y1: &[Self], y2: &[Self]);
    }
    macro_rules! seal {
        ($t:ty, $module:ident) => {
            impl Sealed for $t {
                fn gl_nodes(
                    centr: &[Self],
                    hlgth: &[Self],
                    x: Self,
                    minus: &mut [Self],
                    plus: &mut [Self],
                ) {
                    crate::simd::$module::gl_nodes(centr, hlgth, x, minus, plus);
                }
                fn gl_add_pair(sum: &mut [Self], w: Self, f1: &[Self], f2: &[Self]) {
                    crate::simd::$module::gl_add_pair(sum, w, f1, f2);
                }
                fn gl_add_centre(sum: &mut [Self], w: Self, fc: &[Self]) {
                    crate::simd::$module::gl_add_centre(sum, w, fc);
                }
                fn trapezoid_add(value: &mut [Self], dx: &[Self], y0: &[Self], y1: &[Self]) {
                    crate::simd::$module::trapezoid_add(value, dx, y0, y1);
                }
                fn simpson_add(sum: &mut [Self], y0: &[Self], y1: &[Self], y2: &[Self]) {
                    crate::simd::$module::simpson_add(sum, y0, y1, y2);
                }
            }
        };
    }
    seal!(f32, f32);
    seal!(f64, f64);
}

/// A binary floating-point type that the rules accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 0.5.
    const HALF: Self;
    /// The machine epsilon (the distance from 1 to the next larger value; QUADPACK `d1mach(4)`).
    const EPSILON: Self;
    /// The smallest positive normal value (QUADPACK `d1mach(1)`).
    const MIN_POSITIVE: Self;
    /// The largest finite value (QUADPACK `d1mach(2)`).
    const MAX: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    fn abs(self) -> Self;
    /// The smaller of two values (the other one when one is NaN).
    fn min(self, other: Self) -> Self;
    /// The larger of two values (the other one when one is NaN).
    fn max(self, other: Self) -> Self;
    /// The largest integer value not above `self` (libm).
    fn floor(self) -> Self;
    /// The smallest integer value not below `self` (libm).
    fn ceil(self) -> Self;
    /// The magnitude of `self` with the sign of `sign` (libm).
    fn copysign(self, sign: Self) -> Self;
    /// The square root (libm).
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    fn ln_1p(self) -> Self;
    /// `self` raised to the power `e` (libm).
    fn powf(self, e: Self) -> Self;
    /// The sine (libm).
    fn sin(self) -> Self;
    /// The cosine (libm).
    fn cos(self) -> Self;
    /// The hyperbolic sine (libm).
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    fn cosh(self) -> Self;
    /// The hyperbolic tangent (libm).
    fn tanh(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $m:ident { $($name:ident = $f:path),* $(,)? }) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const HALF: Self = 0.5;
            const EPSILON: Self = <$t>::EPSILON;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MAX: Self = <$t>::MAX;
            const INFINITY: Self = <$t>::INFINITY;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                v as $t
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                v as $t
            }
            #[inline]
            fn to_f64(self) -> f64 {
                self as f64
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other || other.is_nan() { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other || other.is_nan() { self } else { other }
            }
            $(
                #[inline]
                fn $name(self) -> Self {
                    $f(self)
                }
            )*
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $m::copysign(self, sign)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $m::pow(self, e)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

mod f32m {
    pub(super) use libm::{copysignf as copysign, powf as pow};
}

mod f64m {
    pub(super) use libm::{copysign, pow};
}

impl_float!(f32, u32, f32m {
    floor = libm::floorf,
    ceil = libm::ceilf,
    sqrt = libm::sqrtf,
    exp = libm::expf,
    exp_m1 = libm::expm1f,
    ln = libm::logf,
    ln_1p = libm::log1pf,
    sin = libm::sinf,
    cos = libm::cosf,
    sinh = libm::sinhf,
    cosh = libm::coshf,
    tanh = libm::tanhf,
});
impl_float!(f64, u64, f64m {
    floor = libm::floor,
    ceil = libm::ceil,
    sqrt = libm::sqrt,
    exp = libm::exp,
    exp_m1 = libm::expm1,
    ln = libm::log,
    ln_1p = libm::log1p,
    sin = libm::sin,
    cos = libm::cos,
    sinh = libm::sinh,
    cosh = libm::cosh,
    tanh = libm::tanh,
});

#[cfg(test)]
#[expect(
    clippy::float_cmp_const,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::sinh(0.0_f64), 0.0);
        assert_eq!(Float::cosh(0.0_f64), 1.0);
        assert_eq!(Float::tanh(0.0_f32), 0.0);
        assert_eq!(Float::floor(-1.5_f64), -2.0);
        assert_eq!(Float::ceil(1.25_f32), 2.0);
        assert_eq!(Float::copysign(2.0_f64, -0.0), -2.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn min_max_and_flags() {
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
        assert_eq!(Float::max(f64::NAN, 2.0), 2.0);
        assert_eq!(Float::min(3.0_f64, f64::NAN), 3.0);
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_u32(7), 7.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::HALF, 0.5);
        assert_eq!(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE);
        assert_eq!(<f32 as Float>::MAX, f32::MAX);
    }
}
