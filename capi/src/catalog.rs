//! Fixture catalog callbacks for binding tests, not part of the C API or its header.
#[path = "../../tests/common/catalog.rs"]
#[expect(
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unreadable_literal,
    unreachable_pub,
    reason = "the shared test catalog lives outside this crate and is not changed here"
)]
#[cfg_attr(
    not(test),
    expect(
        clippy::enum_glob_use,
        dead_code,
        reason = "shared catalog uses enum variants directly"
    )
)]
mod catalog_problems;
/// Alias that keeps the `common::catalog::PROBLEMS` paths of this file.
mod common {
    pub(super) use super::catalog_problems as catalog;
}
use core::ffi::c_void;

/// Number of problems available to the test callbacks.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_catalog_len() -> u32 {
    u32::try_from(common::catalog::PROBLEMS.len()).unwrap_or(u32::MAX)
}

/// Evaluate a catalog integrand, returning NaN for null context or an invalid index.
///
/// # Safety
/// A non-null `ctx` must point to a live, aligned `u32` for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_quad_catalog_f(x: f64, ctx: *mut c_void) -> f64 {
    std::panic::catch_unwind(|| {
        if ctx.is_null() {
            return f64::NAN;
        }
        // SAFETY: the caller guarantees a live, aligned u32; null was checked.
        let index = unsafe { ctx.cast::<u32>().read() };
        common::catalog::PROBLEMS
            .get(usize::try_from(index).unwrap_or(usize::MAX))
            .map_or(f64::NAN, |p| p.f(x))
    })
    .unwrap_or(f64::NAN)
}

/// Evaluate with f64 catalog arithmetic, then round once to f32, as fixture replay does.
///
/// # Safety
/// A non-null `ctx` must point to a live, aligned `u32` for the duration of the call.
#[unsafe(no_mangle)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the one f64 to f32 rounding is the documented replay contract"
)]
pub unsafe extern "C" fn rm_quad_catalog_f_f32(x: f32, ctx: *mut c_void) -> f32 {
    // SAFETY: the caller supplies the context required by the f64 callback.
    unsafe { rm_quad_catalog_f(f64::from(x), ctx) as f32 }
}
