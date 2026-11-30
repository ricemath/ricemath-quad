//! One-dimensional numerical integration for `f32` and `f64`.
//!
//! The rules take a closure `f: FnMut(T) -> T` and the limits of integration, and are generic
//! over the sealed trait [`Float`]. The adaptive routines take the same [`Options`] (absolute
//! and relative tolerance, evaluation limit) and return an [`Integral`] with the value, the
//! error estimate, the counts and a [`Status`], or an [`Error`]. The adaptive QUADPACK routines
//! use a caller-owned [`Workspace`] of fixed capacity.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. Today
//! the fixed rules are written: [`gauss_legendre()`] and the six Gauss-Kronrod pairs of
//! QUADPACK ([`gauss_kronrod()`]). Each other module holds the description of the functions
//! that a row writes.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_quad::{Pair, gauss_kronrod, gauss_legendre};
//! let v = gauss_legendre(|x: f64| x.exp(), 0.0, 1.0, 10).unwrap();
//! assert!((v - (1.0_f64.exp() - 1.0)).abs() < 1e-15);
//! let r = gauss_kronrod(|x: f64| x.sqrt(), 0.0, 1.0, Pair::Gk15).unwrap();
//! assert!((r.result - 2.0 / 3.0).abs() <= r.abserr);
//! ```
//! Adaptive and sampled-data routines are also available at the crate root:
//!
//! ```
//! use ricemath_quad::{
//!     qag, qags, qagi, tanh_sinh, exp_sinh, sinh_sinh, romberg, adaptive_simpson,
//!     trapezoid, trapezoid_x, simpson, EpsilonTable, Extrapolation, Pair, Options, Workspace,
//! };
//! let result = qag(|x: f64| x * x, 0.0, 1.0, Pair::Gk21,
//!                  &Options::default(), &mut Workspace::<_, 50>::new()).unwrap();
//! assert!((result.value - 1.0 / 3.0).abs() < 1e-14);
//! let mut table = EpsilonTable::<f64>::new();
//! let estimate: Extrapolation<f64> = table.push(1.0);
//! assert_eq!(estimate.value, 1.0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod options;
mod outcome;
#[rustfmt::skip]
#[path = "generated/tables.rs"]
mod tables;
mod workspace;

pub mod adaptive_simpson;
pub mod exp_sinh;
pub mod extrapolation;
pub mod gauss;
pub mod kronrod;
pub mod qag;
pub mod qagi;
pub mod qags;
pub mod romberg;
pub mod sampled;
pub mod sinh_sinh;
pub mod tanh_sinh;

pub use float::Float;
pub use options::Options;
pub use outcome::{Error, Integral, Status};
pub use workspace::{Segment, Workspace};

// Root-level re-exports of the rules. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use gauss::{GAUSS_LEGENDRE_ORDERS, gauss_legendre};
pub use kronrod::{Pair, RuleEstimate, gauss_kronrod};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
