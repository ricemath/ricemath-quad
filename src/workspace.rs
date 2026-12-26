//! The work area of the adaptive QUADPACK routines: a fixed number of subintervals.

use crate::float::Float;

/// One subinterval of the partition of an adaptive routine.
/// Endpoints use coordinate units; `result` and `abserr` use integral units.
/// `level` is a dimensionless count. Stored values retain the caller type `T`.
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
    ///
    /// # Usage
    /// Create storage before calling [`crate::qag()`], [`crate::qags()`] or [`crate::qagi()`].
    /// `T` is `f32` or `f64`; `N` counts subintervals, not function evaluations.
    /// The default capacity is 50. Zero capacity is allowed, but a nonempty
    /// integration then stops with [`crate::Status::SubdivisionLimit`].
    /// Reuse an existing workspace between calls instead of constructing another;
    /// the routines clear it when they start integration.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::Workspace;
    /// let work = Workspace::<f64>::new();
    /// assert_eq!(work.capacity(), 50);
    /// assert!(work.is_empty());
    /// ```
    ///
    /// # See also
    /// [`Self::clear`] empties existing storage; [`Self::capacity`] reports its limit.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspacenew`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            segments: [Self::EMPTY; N],
            len: 0,
        }
    }

    /// The largest number of subintervals, `N`.
    ///
    /// # Usage
    /// Inspect the fixed storage limit before choosing an integration workspace.
    /// The result is a count of subintervals, including zero for `N = 0`, and is
    /// unchanged by integration or clearing. Use [`Self::len`] for current usage.
    /// Increasing the evaluation budget does not increase this capacity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::Workspace;
    /// let work = Workspace::<f32, 50>::new();
    /// assert_eq!(work.capacity(), 50);
    /// assert_eq!(work.len(), 0);
    /// ```
    ///
    /// # See also
    /// [`Self::new`] selects capacity through `N`; [`Self::len`] counts used slots.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspacecapacity`.
    pub fn capacity(&self) -> usize {
        N
    }

    /// The number of subintervals now in the work area.
    ///
    /// # Usage
    /// Inspect how many subintervals an adaptive integration retained.
    /// The count lies in `0..=N`; it is neither the capacity nor an evaluation count.
    /// Use [`Self::is_empty`] when only the absence of subintervals matters.
    /// A new or cleared workspace has length zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{qags, Options, Workspace};
    /// let mut work = Workspace::<f64>::new();
    /// qags(|_| 1.0, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    /// assert_eq!(work.len(), 1);
    /// assert_eq!(work.segments().len(), work.len());
    /// ```
    ///
    /// # See also
    /// [`Self::capacity`] counts available slots; [`Self::segments`] exposes used slots;
    /// [`Self::is_empty`] tests for no slots in use.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspacelen`.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when the work area holds no subinterval.
    ///
    /// # Usage
    /// Check for the absence of a retained partition before inspecting its segments.
    /// This tests whether the length is zero, even when capacity is nonzero.
    /// Use [`Self::len`] for the actual subinterval count. An empty workspace does
    /// not by itself indicate convergence; inspect the returned integral's status.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{qags, Options, Workspace};
    /// let mut work = Workspace::<f64>::new();
    /// assert!(work.is_empty());
    /// qags(|_| 1.0, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    /// assert!(!work.is_empty());
    /// ```
    ///
    /// # See also
    /// [`Self::len`] gives the count; [`Self::clear`] removes the retained partition.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspaceis_empty`.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Removes every subinterval.
    ///
    /// # Usage
    /// Discard a retained partition while keeping the same capacity and float type.
    /// This sets the length to zero; it does not integrate or change a previously
    /// returned integral. The adaptive routines clear storage when integration starts,
    /// so manual clearing is unnecessary merely to reuse it for another integration.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{qags, Options, Workspace};
    /// let mut work = Workspace::<f64>::new();
    /// qags(|_| 1.0, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    /// assert!(!work.is_empty());
    /// work.clear();
    /// assert!(work.is_empty());
    /// assert_eq!(work.capacity(), 50);
    /// ```
    ///
    /// # See also
    /// [`Self::new`] constructs fresh storage; [`Self::is_empty`] checks the result.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspaceclear`.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// The subintervals now in the work area, in the order of the routine.
    ///
    /// # Usage
    /// Inspect the retained subinterval endpoints, integrals, errors and levels.
    /// The slice contains `len()` entries, possibly none, rather than all `N` slots.
    /// For finite-range routines, endpoints have the input coordinate's units;
    /// [`crate::qagi()`] instead stores dimensionless transformed coordinates in `[0, 1]`.
    /// Entries are not sorted by coordinate or error; use [`Self::largest_error`]
    /// to locate the largest error estimate or [`Self::sums`] for partition totals.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{qags, Options, Workspace};
    /// let mut work = Workspace::<f64>::new();
    /// qags(|_| 1.0, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    /// let segment = &work.segments()[0];
    /// assert_eq!((segment.a, segment.b), (0.0, 1.0));
    /// assert_eq!(segment.level, 0);
    /// ```
    ///
    /// # See also
    /// [`Self::len`] counts entries; [`Self::largest_error`] finds an error maximum;
    /// [`Self::sums`] totals the stored estimates.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspacesegments`.
    pub fn segments(&self) -> &[Segment<T>] {
        &self.segments[..self.len]
    }

    /// The index of the first subinterval with the largest error estimate, or `None` when
    /// the work area is empty.
    ///
    /// # Usage
    /// Find the subinterval with the largest stored absolute error estimate.
    /// The returned index addresses [`Self::segments`] and lies in `0..self.len()`;
    /// equal largest estimates select the first entry. An empty workspace returns
    /// `None`, so handle that case before indexing. This selects an error estimate,
    /// not the largest interval width or the largest integral value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{qags, Options, Workspace};
    /// let mut work = Workspace::<f64>::new();
    /// assert_eq!(work.largest_error(), None);
    /// qags(|_| 1.0, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    /// assert_eq!(work.largest_error(), Some(0));
    /// ```
    ///
    /// # See also
    /// [`Self::segments`] exposes the selected entry; [`Self::sums`] totals all errors.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspacelargest_error`.
    pub fn largest_error(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        let all = self.segments();
        for (i, s) in all.iter().enumerate() {
            if best.is_none_or(|j| all.get(j).is_none_or(|b| s.abserr > b.abserr)) {
                best = Some(i);
            }
        }
        best
    }

    /// The sum of the results and the sum of the error estimates of the subintervals, added in
    /// index order.
    ///
    /// # Usage
    /// Obtain `(integral_sum, error_sum)` for the retained partition; both are zero
    /// when empty. Both components have the integral's units (integrand times
    /// coordinate); the second is an absolute error estimate, not a relative error.
    /// These are ordinary sums in index order. For [`crate::qags()`] and [`crate::qagi()`],
    /// extrapolation can make the returned integral differ from these totals;
    /// [`crate::qagi()`] also applies reversed-limit signs only to its returned value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_quad::{qags, Options, Workspace};
    /// let mut work = Workspace::<f64>::new();
    /// assert_eq!(work.sums(), (0.0, 0.0));
    /// qags(|_| 1.0, 0.0, 1.0, &Options::default(), &mut work).unwrap();
    /// let (value, abserr) = work.sums();
    /// assert!((value - 1.0).abs() <= abserr);
    /// assert!(abserr >= 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::segments`] provides individual estimates;
    /// [`Self::largest_error`] selects the largest error contribution.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/workspace.md#workspacesums`.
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
mod tests {
    use super::{Segment, Workspace};

    #[test]
    fn empty_and_filled() {
        let mut w = Workspace::<f64, 4>::new();
        assert!(w.is_empty());
        assert_eq!(w.largest_error(), None);
        assert_eq!(w.sums(), (0.0, 0.0));
        for (slot, (i, e)) in
            w.segments
                .iter_mut()
                .zip([(0.0, 0.5), (1.0, 2.0), (2.0, 2.0), (3.0, 1.0)])
        {
            *slot = Segment {
                a: i,
                b: i + 1.0,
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
        assert_eq!(w.segments().len(), 0);
        let d: Workspace<f32> = Workspace::default();
        assert_eq!(d.capacity(), 50);
    }
}
