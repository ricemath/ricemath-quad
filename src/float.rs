//! The float trait of the crate: the constants and operations that the rules need, for `f32`
//! and `f64`.
//!
//! Arithmetic in generic algorithms uses the caller type, including intermediate values.
//! Converting a stored f64 coefficient to f32 once does not promote subsequent arithmetic.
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
                    #[cfg(feature = "simd")]
                    crate::simd::$module::gl_nodes(centr, hlgth, x, minus, plus);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::gl_nodes(centr, hlgth, x, minus, plus);
                }
                fn gl_add_pair(sum: &mut [Self], w: Self, f1: &[Self], f2: &[Self]) {
                    #[cfg(feature = "simd")]
                    crate::simd::$module::gl_add_pair(sum, w, f1, f2);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::gl_add_pair(sum, w, f1, f2);
                }
                fn gl_add_centre(sum: &mut [Self], w: Self, fc: &[Self]) {
                    #[cfg(feature = "simd")]
                    crate::simd::$module::gl_add_centre(sum, w, fc);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::gl_add_centre(sum, w, fc);
                }
                fn trapezoid_add(value: &mut [Self], dx: &[Self], y0: &[Self], y1: &[Self]) {
                    #[cfg(feature = "simd")]
                    crate::simd::$module::trapezoid_add(value, dx, y0, y1);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::trapezoid_add(value, dx, y0, y1);
                }
                fn simpson_add(sum: &mut [Self], y0: &[Self], y1: &[Self], y2: &[Self]) {
                    #[cfg(feature = "simd")]
                    crate::simd::$module::simpson_add(sum, y0, y1, y2);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::simpson_add(sum, y0, y1, y2);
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
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    #[must_use]
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (the other one when one is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (the other one when one is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The largest integer value not above `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// The smallest integer value not below `self` (libm).
    #[must_use]
    fn ceil(self) -> Self;
    /// The magnitude of `self` with the sign of `sign` (libm).
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The hyperbolic sine (libm).
    #[must_use]
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    #[must_use]
    fn cosh(self) -> Self;
    /// The hyperbolic tangent (libm).
    #[must_use]
    fn tanh(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Float::from_f64 rounds to the nearest f32, including overflow and subnormal values"
)]
fn narrow_f64(v: f64) -> f32 {
    v as f32
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $m:ident, $v:ident => $from:expr, $u:ident => $uint:expr, { $($name:ident = $f:path),* $(,)? }) => {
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
            fn from_f64($v: f64) -> Self {
                $from
            }
            #[inline]
            fn from_u32($u: u32) -> Self {
                $uint
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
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

impl_float!(f32, u32, f32m, v => narrow_f64(v), u => narrow_f64(f64::from(u)), {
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
impl_float!(f64, u64, f64m, v => v, u => f64::from(u), {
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
        assert_eq!(<f32 as Float>::HALF.to_bits(), 0.5_f32.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
    }
}
