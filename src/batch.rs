//! Allocation-free batches with the arithmetic order of the scalar rules.
mod kernel;
use crate::{Error, Float, outcome::check_finite_limits, tables};
use core::fmt;
/// Maximum number of lanes in a stack chunk.
pub const BATCH_CHUNK: usize = 64;
/// A batch shape error, detected before evaluating any lane.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// An argument has the wrong number of lanes.
    LengthMismatch {
        /// Name of the argument.
        argument: &static
