//! Wynn's epsilon algorithm in the form of QUADPACK `dqelg`, used by `qags`.
//!
//! The condensed table needs no allocation. Its length can decrease when nearly equal
//! elements or irregular behavior make part of the table unusable.

use crate::Float;

/// A sequence estimate and absolute error, as returned by QUADPACK `dqelg` for `qags`.
/// Both fields have the units of the sequence terms and use the caller type `T`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extrapolation<T> {
    /// The extrapolated sequence limit (QUADPACK `result`).
    pub value: T,
    /// The absolute error estimate (QUADPACK `abserr`); `T::MAX` means unknown.
    pub abserr: T,
}

/// The condensed epsilon table of QUADPACK `dqelg`, used for extrapolation by `qags`.
/// Arithmetic uses the caller type `T`, including intermediate extrapolation differences.
/// Source/read status is recorded in `spec/epsilon_table.yaml`.
#[derive(Clone, Debug)]
pub struct EpsilonTable<T> {
    epstab: [T; 52],
    res3la: [T; 3],
    n: usize,
    nres: usize,
}

impl<T: Float> EpsilonTable<T> {
    /// Creates an empty `dqelg` table, ready for the sequence of areas computed by `qags`.
    ///
    /// # Usage
    /// To accelerate your own slowly converging sequence; use [`qags`](fn@crate::qags) if the
    /// sequence comes from an integral. It takes no input; use one table per sequence.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::EpsilonTable;
    /// let table = EpsilonTable::<f64>::new();
    /// assert!(table.is_empty());
    /// ```
    ///
    /// # See also
    /// - [`push`](Self::push): adds a term and extrapolates.
    /// - [`append`](Self::append): adds a term only.
    #[must_use]
    pub fn new() -> Self {
        Self {
            epstab: [T::ZERO; 52],
            res3la: [T::ZERO; 3],
            n: 0,
            nres: 0,
        }
    }

    /// Returns QUADPACK's current `n`, which `dqelg` may reduce during `qags` extrapolation.
    ///
    /// # Usage
    /// To inspect the table size; use [`is_empty`](Self::is_empty) to test for no terms.
    /// It is not the count of calls: [`push`](Self::push) can shrink it.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::EpsilonTable;
    /// let mut table = EpsilonTable::<f64>::new();
    /// table.append(1.5);
    /// table.append(1.25);
    /// assert_eq!(table.len(), 2);
    /// ```
    ///
    /// # See also
    /// - [`is_empty`](Self::is_empty): whether the size is 0.
    /// - [`append`](Self::append): grows the table by one term.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Reports whether the `dqelg` table has no sequence terms yet.
    ///
    /// # Usage
    /// To tell a fresh table from a used one; use [`len`](Self::len) for the number of terms.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::EpsilonTable;
    /// let mut table = EpsilonTable::<f64>::new();
    /// assert!(table.is_empty());
    /// table.append(1.0);
    /// assert!(!table.is_empty());
    /// ```
    ///
    /// # See also
    /// - [`len`](Self::len): the current size.
    /// - [`new`](Self::new): creates an empty table.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Stores a term without extrapolation, like `rlist2(numrl2) = area` in `qags`.
    ///
    /// If the 50-element `dqelg` limit is reached, discards the oldest two entries
    /// to preserve the parity of the condensed table before storing the term.
    ///
    /// # Usage
    /// For a term that needs no estimate yet; use [`push`](Self::push) to get one.
    /// `value` is a term in the units of the sequence limit; give finite terms in order.
    /// A common mistake is to expect a result from this call, or to push the same term again.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::EpsilonTable;
    /// let mut table = EpsilonTable::<f64>::new();
    /// table.append(1.5);
    /// assert_eq!(table.len(), 1);
    /// ```
    ///
    /// # See also
    /// - [`push`](Self::push): appends and extrapolates.
    /// - [`len`](Self::len): the size after the call.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/extrapolation.md#epsilontableappend`.
    /// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (algorithm; locator: subroutine dqelg (prologue and code); read: direct).
    pub fn append(&mut self, value: T) {
        if self.n == 50 {
            self.epstab.copy_within(2..50, 0);
            self.n = 48;
        }
        if let Some(entry) = self.epstab.get_mut(self.n) {
            *entry = value;
            self.n += 1;
        }
    }

    /// Adds the next term of a series and guesses the limit of the series.
    /// Use it when a slow series approaches its final value one step at a time.
    ///
    /// Appends a term and performs a QUADPACK `dqelg` step, as used by `qags`.
    ///
    /// The first two calls return `T::MAX` as the error. Later steps use the last
    /// three results, unless `dqelg` detects convergence directly in the table.
    /// After convergence the table is compacted so subsequent terms can be pushed.
    ///
    /// # Usage
    /// To estimate the limit of a sequence as terms arrive; use [`qags`](fn@crate::qags) for
    /// integrals with endpoint singularities. `value` is the next finite term, in the units of
    /// the limit; both `f32` and `f64` work, with rounding at the type's epsilon.
    /// Do not read `abserr == T::MAX` as an error size: it means unknown.
    /// Do not also [`append`](Self::append) the same term.
    ///
    /// # Examples
    /// ```
    /// use ricemath_quad::EpsilonTable;
    /// let mut table = EpsilonTable::<f64>::new();
    /// table.push(1.5);
    /// table.push(1.25);
    /// let estimate = table.push(1.125);
    /// assert!((estimate.value - 1.0).abs() < 1e-14);
    /// ```
    ///
    /// # How it fits
    /// The method is Wynn's epsilon algorithm, a form of [series acceleration](https://en.wikipedia.org/wiki/Series_acceleration) (see also the [Shanks transformation](https://en.wikipedia.org/wiki/Shanks_transformation)).
    /// [`qags`](fn@crate::qags) uses the same table on the partial sums of an integral.
    ///
    /// # See also
    /// - [`append`](Self::append): stores a term without extrapolation.
    /// - [`qags`](fn@crate::qags): integration that uses this table.
    /// - [`romberg`](fn@crate::romberg): Richardson extrapolation of trapezoid sums.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/extrapolation.md#epsilontablepush`.
    /// - Piessens, QUADPACK Fortran routines dqag, dqage, dqags, dqagse, dqagi, dqagie, dqk15 to dqk61, dqk15i, dqelg, dqpsrt (public domain) (algorithm; locator: subroutine dqelg (prologue and code); read: direct).
    /// - Wynn 1956, On a Device for Computing the e m (S n ) Transformation (see-also; locator: missing; read: none).
    pub fn push(&mut self, value: T) -> Extrapolation<T> {
        self.append(value);
        self.nres += 1;
        // Private table indices are bounded by append and dqelg's compaction.
        // If that invariant fails, report an unknown error instead of panicking.
        self.extrapolate(value)
            .unwrap_or_else(|| Self::estimate(value, T::MAX))
    }

    fn extrapolate(&mut self, value: T) -> Option<Extrapolation<T>> {
        if self.n < 3 {
            return Some(Self::estimate(value, T::MAX));
        }
        let num = self.n;
        let (result, mut abserr, converged) = self.diagonal(value)?;
        self.compact(num)?;
        if converged {
            return Some(Self::estimate(result, abserr));
        }
        if self.nres < 4 {
            *self.res3la.get_mut(self.nres - 1)? = result;
            abserr = T::MAX;
        } else {
            let [first, second, third] = &mut self.res3la;
            abserr = (result - *third).abs() + (result - *second).abs() + (result - *first).abs();
            *first = *second;
            *second = *third;
            *third = result;
        }
        Some(Self::estimate(result, abserr))
    }

    fn diagonal(&mut self, value: T) -> Option<(T, T, bool)> {
        let mut result = value;
        let mut abserr = T::MAX;
        let newelm = (self.n - 1) / 2;
        let mut converged = false;
        // Indices k1, k2 and k3 below are zero-based versions of dqelg's indices.
        let mut k1 = self.n - 1;
        *self.epstab.get_mut(self.n + 1)? = *self.epstab.get(self.n - 1)?;
        *self.epstab.get_mut(self.n - 1)? = T::MAX;
        for i in 1..=newelm {
            let k2 = k1 - 1;
            let k3 = k1 - 2;
            let mut res = *self.epstab.get(k1 + 2)?;
            let e0 = *self.epstab.get(k3)?;
            let e1 = *self.epstab.get(k2)?;
            let e2 = res;
            let e1abs = e1.abs();
            let delta2 = e2 - e1;
            let err2 = delta2.abs();
            let tol2 = e2.abs().max(e1abs) * T::EPSILON;
            let delta3 = e1 - e0;
            let err3 = delta3.abs();
            let tol3 = e1abs.max(e0.abs()) * T::EPSILON;
            if err2 <= tol2 && err3 <= tol3 {
                result = res;
                abserr = err2 + err3;
                // Finish compacting the table before accepting another term. The
                // converged diagonal needs no further reciprocal differences.
                *self.epstab.get_mut(k1)? = e1;
                self.n = i + i - 1;
                converged = true;
                break;
            }
            let e3 = *self.epstab.get(k1)?;
            *self.epstab.get_mut(k1)? = e1;
            let delta1 = e1 - e3;
            let err1 = delta1.abs();
            let tol1 = e1abs.max(e3.abs()) * T::EPSILON;
            if err1 <= tol1 || err2 <= tol2 || err3 <= tol3 {
                self.n = i + i - 1;
                break;
            }
            let ss = (T::ONE / delta1 + T::ONE / delta2) - T::ONE / delta3;
            if (ss * e1).abs() <= T::from_f64(0.0001) {
                self.n = i + i - 1;
                break;
            }
            res = e1 + T::ONE / ss;
            *self.epstab.get_mut(k1)? = res;
            k1 -= 2;
            let error = err2 + (res - e2).abs() + err3;
            if error <= abserr {
                abserr = error;
                result = res;
            }
        }

        Some((result, abserr, converged))
    }

    fn compact(&mut self, num: usize) -> Option<()> {
        let newelm = (num - 1) / 2;
        if self.n == 50 {
            self.n = 49;
        }
        let mut ib = usize::from(num % 2 == 0);
        for _ in 0..=newelm {
            *self.epstab.get_mut(ib)? = *self.epstab.get(ib + 2)?;
            ib += 2;
        }
        if num != self.n {
            let offset = num - self.n;
            for i in 0..self.n {
                *self.epstab.get_mut(i)? = *self.epstab.get(offset + i)?;
            }
        }
        Some(())
    }

    fn estimate(value: T, abserr: T) -> Extrapolation<T> {
        Extrapolation {
            value,
            abserr: abserr.max(T::from_u32(5) * T::EPSILON * value.abs()),
        }
    }
}

impl<T: Float> Default for EpsilonTable<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod mutation_tests {
    use super::EpsilonTable;

    #[test]
    fn settled_history_error_includes_all_three_estimates() {
        let mut table = EpsilonTable::<f64>::new();
        table.append(1.0);
        table.append(2.0);
        // A geometric triple extrapolates exactly to zero. The stored estimates
        // have unit-spaced distances 1, 2 and 3 from that limit.
        table.nres = 3;
        table.res3la = [-1.0, -2.0, -3.0];
        let estimate = table.push(4.0);
        assert_eq!(estimate.value, 0.0);
        assert_eq!(estimate.abserr, 6.0);
        assert_eq!(table.res3la, [-2.0, -3.0, 0.0]);
    }
}
