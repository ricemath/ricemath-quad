#![expect(
    clippy::must_use_candidate,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    clippy::bool_to_int_with_if,
    clippy::unused_self,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Wynn's epsilon algorithm in the form of QUADPACK `dqelg`, used by `qags`.
//!
//! The condensed table needs no allocation. Its length can decrease when nearly equal
//! elements or irregular behavior make part of the table unusable.

use crate::Float;

/// A sequence estimate and absolute error, as returned by QUADPACK `dqelg` for `qags`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extrapolation<T> {
    /// The extrapolated sequence limit (QUADPACK `result`).
    pub value: T,
    /// The absolute error estimate (QUADPACK `abserr`); `T::MAX` means unknown.
    pub abserr: T,
}

/// The condensed epsilon table of QUADPACK `dqelg`, used for extrapolation by `qags`.
#[derive(Clone, Debug)]
pub struct EpsilonTable<T> {
    epstab: [T; 52],
    res3la: [T; 3],
    n: usize,
    nres: usize,
}

impl<T: Float> EpsilonTable<T> {
    /// Creates an empty `dqelg` table, ready for the sequence of areas computed by `qags`.
    pub fn new() -> Self {
        Self {
            epstab: [T::ZERO; 52],
            res3la: [T::ZERO; 3],
            n: 0,
            nres: 0,
        }
    }

    /// Returns QUADPACK's current `n`, which `dqelg` may reduce during `qags` extrapolation.
    pub fn len(&self) -> usize {
        self.n
    }

    /// Reports whether the `dqelg` table has no sequence terms yet.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Stores a term without extrapolation, like `rlist2(numrl2) = area` in `qags`.
    ///
    /// If the 50-element `dqelg` limit is reached, discards the oldest two entries
    /// to preserve the parity of the condensed table before storing the term.
    pub fn append(&mut self, value: T) {
        if self.n == 50 {
            self.epstab.copy_within(2..50, 0);
            self.n = 48;
        }
        self.epstab[self.n] = value;
        self.n += 1;
    }

    /// Appends a term and performs a QUADPACK `dqelg` step, as used by `qags`.
    ///
    /// The first two calls return `T::MAX` as the error. Later steps use the last
    /// three results, unless `dqelg` detects convergence directly in the table.
    /// After convergence the table is compacted so subsequent terms can be pushed.
    ///
    /// ```
    /// use ricemath_quad::extrapolation::EpsilonTable;
    /// let mut table = EpsilonTable::<f64>::new();
    /// table.push(1.5);
    /// table.push(1.25);
    /// let estimate = table.push(1.125);
    /// assert!((estimate.value - 1.0).abs() < 1e-14);
    /// ```
    pub fn push(&mut self, value: T) -> Extrapolation<T> {
        self.append(value);
        self.nres += 1;
        let mut result = value;
        let mut abserr = T::MAX;
        if self.n < 3 {
            return self.estimate(result, abserr);
        }

        let newelm = (self.n - 1) / 2;
        let num = self.n;
        let mut converged = false;
        // Indices k1, k2 and k3 below are zero-based versions of dqelg's indices.
        let mut k1 = self.n - 1;
        self.epstab[self.n + 1] = self.epstab[self.n - 1];
        self.epstab[self.n - 1] = T::MAX;
        for i in 1..=newelm {
            let k2 = k1 - 1;
            let k3 = k1 - 2;
            let mut res = self.epstab[k1 + 2];
            let e0 = self.epstab[k3];
            let e1 = self.epstab[k2];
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
                self.epstab[k1] = e1;
                self.n = i + i - 1;
                converged = true;
                break;
            }
            let e3 = self.epstab[k1];
            self.epstab[k1] = e1;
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
            self.epstab[k1] = res;
            k1 -= 2;
            let error = err2 + (res - e2).abs() + err3;
            if error <= abserr {
                abserr = error;
                result = res;
            }
        }

        if self.n == 50 {
            self.n = 49;
        }
        let mut ib = if num % 2 == 0 { 1 } else { 0 };
        for _ in 0..=newelm {
            self.epstab[ib] = self.epstab[ib + 2];
            ib += 2;
        }
        if num != self.n {
            let offset = num - self.n;
            for i in 0..self.n {
                self.epstab[i] = self.epstab[offset + i];
            }
        }
        if converged {
            return self.estimate(result, abserr);
        }
        if self.nres < 4 {
            self.res3la[self.nres - 1] = result;
            abserr = T::MAX;
        } else {
            abserr = (result - self.res3la[2]).abs()
                + (result - self.res3la[1]).abs()
                + (result - self.res3la[0]).abs();
            self.res3la[0] = self.res3la[1];
            self.res3la[1] = self.res3la[2];
            self.res3la[2] = result;
        }
        self.estimate(result, abserr)
    }

    fn estimate(&self, value: T, abserr: T) -> Extrapolation<T> {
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
