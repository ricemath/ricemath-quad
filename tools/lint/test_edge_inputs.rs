//! Lint baseline for the independently maintained `edge_inputs` test target.
#[cfg(test)]
#[expect(
    clippy::cognitive_complexity,
    clippy::if_not_else,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreachable,
    trivial_casts,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../../tests/edge_inputs.rs"]
mod edge_inputs;
