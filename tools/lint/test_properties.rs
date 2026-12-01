//! Lint baseline for the independently maintained `properties` test target.
#[cfg(test)]
#[expect(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../../tests/properties.rs"]
mod properties;
