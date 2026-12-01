#![expect(
    clippy::must_use_candidate,
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! The work area of the adaptive QUADPACK routines: a fixed number of subintervals.

use crate::float::Float;

/// One subinterval of the partition of an adaptive routine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment<T> {
    /// The left end (QUADPACK `alist`).
    pub a: T,
    /// The right end (QUADPACK `blist`).
    pub b: T,
    /// The integral over the subinterval (QUADPACK `rlist`).
    pub result: T,
    /// The error estimate over the subinterval (QUADPACK `elist`).
    pub abserr: T,
    /// The number of bisections that made the subinterval (QUADPACK `level`, used by `qags`).
    pub level: u32,
}

/// The caller-owned work area of `qag`, `qags` and `qagi`. Design point Q6 of `PLAN.md`.
///
/// It holds at most `N` subintervals (QUADPACK `limit`); the default `N = 50` is the default
/// `limit` of `scipy.integrate.quad`. It needs no allocation: it can be on the stack or in a
/// `static`. A routine clears it at its start and leaves the final partition in it. When a
/// routine needs more than `N` subintervals, it stops with
/// [`Status::SubdivisionLimit`](crate::Status::SubdivisionLimit) (QUADPACK `ier = 1`).
///
/// ```
/// use ricemath_quad::Workspace;
/// let work: Workspace<f64> = Workspace::new();
/// assert_eq!((work.capacity(), work.len()), (50, 0));
/// let big = Workspace::<f32, 500>::new();
/// assert_eq!(big.capacity(), 500);
/// ```
#[derive(Clone, Debug)]
pub struct Workspace<T, const N: usize = 50> {
    pub(crate) segments: [Segment<T>; N],
    pub(crate) len: usize,
}

impl<T: Float, const N: usize> Workspace<T, N> {
    const EMPTY: Segment<T> = Segment {
        a: T::ZERO,
        b: T::ZERO,
        result: T::ZERO,
        abserr: T::ZERO,
        level: 0,
    };

    /// An empty work area of capacity `N`.
    pub fn new() -> Self {
        Self {
            segments: [Self::EMPTY; N],
            len: 0,
        }
    }

    /// The largest number of subintervals, `N`.
    pub fn capacity(&self) -> usize {
        N
    }

    /// The number of subintervals now in the work area.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when the work area holds no subinterval.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Removes every subinterval.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// The subintervals now in the work area, in the order of the routine.
    pub fn segments(&self) -> &[Segment<T>] {
        &self.segments[..self.len]
    }

    /// The index of the first subinterval with the largest error estimate, or `None` when
    /// the work area is empty.
    pub fn largest_error(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (i, s) in self.segments().iter().enumerate() {
            if best.is_none_or(|j| s.abserr > self.segments[j].abserr) {
                best = Some(i);
            }
        }
        best
    }

    /// The sum of the results and the sum of the error estimates of the subintervals, added in
    /// index order.
    pub fn sums(&self) -> (T, T) {
        let mut r = T::ZERO;
        let mut e = T::ZERO;
        for s in self.segments() {
            r += s.result;
            e += s.abserr;
        }
        (r, e)
    }
}

impl<T: Float, const N: usize> Default for Workspace<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[expect(
    clippy::cast_precision_loss,
    clippy::assert_is_empty,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod tests {
    use super::{Segment, Workspace};

    #[test]
    fn empty_and_filled() {
        let mut w = Workspace::<f64, 4>::new();
        assert!(w.is_empty());
        assert_eq!(w.largest_error(), None);
        assert_eq!(w.sums(), (0.0, 0.0));
        for (i, e) in [0.5, 2.0, 2.0, 1.0].into_iter().enumerate() {
            w.segments[i] = Segment {
                a: i as f64,
                b: i as f64 + 1.0,
                result: 1.0,
                abserr: e,
                level: 1,
            };
        }
        w.len = 4;
        assert_eq!(w.len(), 4);
        assert_eq!(w.largest_error(), Some(1));
        assert_eq!(w.sums(), (4.0, 5.5));
        assert_eq!(w.segments()[3].a, 3.0);
        w.clear();
        assert!(w.segments().is_empty());
        let d: Workspace<f32> = Workspace::default();
        assert_eq!(d.capacity(), 50);
    }
}
