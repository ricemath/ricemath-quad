//! C ABI for quadrature routines. Outputs change only on success.
#[cfg(feature = "catalog")]
pub mod catalog;
use core::ffi::{c_char, c_void};
use ricemath_quad::{Error, Float, Options, Pair, Status};
macro_rules! record {
    ($name:ident [$($extra:ident),*] $doc:literal { $($field:ident: $ty:ty => $text:literal),* $(,)? }) => {
        #[doc = $doc] #[repr(C)] #[derive(Clone, Copy, Debug, PartialEq $(, $extra)*)]
        pub struct $name<T> { $(#[doc = $text] pub $field: $ty),* }
    };
}
record! { RmQuadOptions [Default] "Adaptive tolerances and evaluation budget." {
epsabs: T => "Absolute tolerance.", epsrel: T => "Relative tolerance.",
max_evaluations: u32 => "Evaluation budget.", } }
record! { RmQuadIntegral [Default] "Adaptive integral and termination status." {
    value: T => "Integral approximation.", abserr: T => "Absolute error estimate.",
    evaluations: u32 => "Callback count.", steps: u32 => "Subinterval or level count.",
    status: i32 => "An `RM_QUAD_STATUS` code.",
} }
record! { RmQuadRule [Default] "One Gauss-Kronrod estimate." {
    result: T => "Integral approximation.", abserr: T => "Absolute error estimate.",
    resabs: T => "Integral of the absolute integrand.",
    resasc: T => "Integral of the absolute deviation from the mean.",
    evaluations: u32 => "Callback count.",
} }
record! { RmQuadExtrapolation [Default] "Extrapolated value and error estimate." {
value: T => "Extrapolated value.", abserr: T => "Absolute error estimate.", } }
record! { RmQuadUncertain [Default] "Value of a sampled integral and its standard uncertainty." {
value: T => "Integral value.", uncertainty: T => "Standard uncertainty of the value.", } }
/// Caller-owned error detail shared by both callback precisions.
/// Numeric fields are valid only when their corresponding `set` bit is present;
/// otherwise they are zero. This crate leaves integer detail fields zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmQuadErrorDetail {
    /// The full returned error code, including the argument position.
    pub code: i32,
    /// Bits identifying valid numeric fields.
    pub set: u32,
    /// Expected integer quantity; unused by this crate and always zero.
    pub expected: u64,
    /// Found integer quantity; unused by this crate and always zero.
    pub found: u64,
    /// Integer index; unused by this crate and always zero.
    pub index: u64,
    /// This crate fills only the callback argument `x` at which evaluation failed.
    pub expected_value: f64,
    /// This crate fills only the non-finite `value` returned by the callback.
    pub found_value: f64,
    /// UTF-8 field name, NUL-terminated and zero padded to 32 bytes.
    pub field: [c_char; 32],
    /// UTF-8 reason, NUL-terminated and zero padded to 128 bytes.
    pub reason: [c_char; 128],
}
/// The `expected` integer field is valid.
pub const RM_QUAD_DETAIL_EXPECTED: u32 = 1;
/// The `found` integer field is valid.
pub const RM_QUAD_DETAIL_FOUND: u32 = 2;
/// The `index` integer field is valid.
pub const RM_QUAD_DETAIL_INDEX: u32 = 4;
/// The `expected_value` callback argument field is valid.
pub const RM_QUAD_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The `found_value` callback result field is valid.
pub const RM_QUAD_DETAIL_FOUND_VALUE: u32 = 16;

/// A compact error description with no stored state between calls.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    x: Option<f64>,
    value: Option<f64>,
}

/// Maps a core error to its code, field, reason and callback values.
///
/// # Usage
/// Pass the function's ordered argument names to encode the callback position.
/// Invalid input and unknown errors carry only their kind.
///
/// # Examples
/// `fault_of(&Error::<f64>::InvalidInput { reason: "limits" }, &[])` has code 3.
///
/// # See also
/// [`fault_at`] describes C boundary errors; [`Fault::detail`] materializes details.
#[must_use]
pub fn fault_of<T: Float>(e: &Error<T>, names: &[&str]) -> Fault {
    match e {
        Error::NonFiniteValue { x, value } => Fault {
            x: Some(x.to_f64()),
            value: Some(value.to_f64()),
            ..fault_at(RM_QUAD_NON_FINITE_VALUE, "f", "", names)
        },
        Error::InvalidInput { reason } => fault_at(RM_QUAD_INVALID_INPUT, "", reason, names),
        _ => fault_at(RM_QUAD_UNKNOWN_ERROR, "", "", names),
    }
}

/// Describes a C boundary fault using its kind, argument name and reason.
///
/// # Usage
/// Names absent from the ordered argument list, including empty names, keep the kind alone.
/// Text must have static lifetime; this function performs no allocation.
///
/// # Examples
/// `fault_at(3, "pair", "pair must be 1 to 6", &["f", "pair"])` has code 515.
///
/// # See also
/// [`fault_of`] maps core errors; [`Fault::detail`] produces the caller-owned record.
#[must_use]
pub fn fault_at(kind: i32, name: &'static str, reason: &'static str, names: &[&str]) -> Fault {
    Fault {
        code: if name.is_empty() {
            kind
        } else {
            error_code(kind, name, names)
        },
        field: name,
        reason,
        x: None,
        value: None,
    }
}

impl Fault {
    /// Creates zero-padded details, truncating text only at UTF-8 character boundaries.
    ///
    /// # Usage
    /// Numeric fields without a validity bit remain zero. Callback values use f64 for
    /// both precisions, with f32 values widened exactly.
    ///
    /// # Examples
    /// `fault_at(6, "", "internal error", &[]).detail().code` is 6.
    ///
    /// # See also
    /// [`RmQuadErrorDetail`] defines the layout; [`fault_of`] and [`fault_at`] create faults.
    #[must_use]
    pub fn detail(&self) -> RmQuadErrorDetail {
        let mut detail = RmQuadErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(x) = self.x {
            detail.expected_value = x;
            detail.set |= RM_QUAD_DETAIL_EXPECTED_VALUE;
        }
        if let Some(value) = self.value {
            detail.found_value = value;
            detail.set |= RM_QUAD_DETAIL_FOUND_VALUE;
        }
        detail.field = detail_text(self.field);
        detail.reason = detail_text(self.reason);
        detail
    }
}

fn detail_text<const N: usize>(text: &str) -> [c_char; N] {
    let mut bytes = [0; N];
    let length = text
        .char_indices()
        .map(|(offset, character)| offset + character.len_utf8())
        .take_while(|&end| end <= N.saturating_sub(1))
        .last()
        .unwrap_or(0);
    for (out, byte) in bytes.iter_mut().zip(text.bytes().take(length)) {
        *out = c_char::from_ne_bytes([byte]);
    }
    bytes
}

/// Nullable C callback with caller-owned context; it must not unwind.
pub type RmQuadFn<T> = Option<unsafe extern "C" fn(x: T, ctx: *mut c_void) -> T>;
macro_rules! constants {
    ($t:ty; $($name:ident = $value:expr),* $(,)?) => { $(
        #[doc = concat!(stringify!($name), " ABI code.")]
        pub const $name: $t = $value;
    )* };
}
constants!(i32; RM_QUAD_OK=0, RM_QUAD_NON_FINITE_VALUE=2, RM_QUAD_INVALID_INPUT=3,
    RM_QUAD_NULL_POINTER=5, RM_QUAD_PANIC=6, RM_QUAD_UNKNOWN_ERROR=7);
constants!(u32; RM_QUAD_PAIR_GK15=1, RM_QUAD_PAIR_GK21=2, RM_QUAD_PAIR_GK31=3,
    RM_QUAD_PAIR_GK41=4, RM_QUAD_PAIR_GK51=5, RM_QUAD_PAIR_GK61=6);
macro_rules! statuses {
    ($($variant:ident, $code:ident = $number:literal, $name:literal);* $(;)?) => {
        constants!(i32; $($code = $number,)* RM_QUAD_STATUS_UNKNOWN = 7);
        impl<T> From<ricemath_quad::Integral<T>> for RmQuadIntegral<T> {
            fn from(v: ricemath_quad::Integral<T>) -> Self {
                Self {
                    value: v.value, abserr: v.abserr, evaluations: v.evaluations, steps: v.steps,
                    status: match v.status { $(Status::$variant => $code,)* _ => RM_QUAD_STATUS_UNKNOWN },
                }
            }
        }
        #[cfg(test)]
        #[test]
        fn status_mapping() { $(
            let v = ricemath_quad::Integral { value: 1.0, abserr: 0.0, evaluations: 2,
                steps: 1, status: Status::$variant };
            assert_eq!(RmQuadIntegral::from(v).status, $number);
        )* }
        /// Returns a static NUL-terminated integral-status name.
        #[unsafe(no_mangle)]
        pub extern "C" fn rm_quad_status_name(status: i32) -> *const c_char {
            match status { $($code => $name,)* _ => c"unknown" }.as_ptr()
        }
    };
}
statuses!(
    Converged, RM_QUAD_STATUS_CONVERGED = 0, c"converged";
    SubdivisionLimit, RM_QUAD_STATUS_SUBDIVISION_LIMIT = 1, c"subdivision_limit";
    Roundoff, RM_QUAD_STATUS_ROUNDOFF = 2, c"roundoff";
    BadIntegrand, RM_QUAD_STATUS_BAD_INTEGRAND = 3, c"bad_integrand";
    NoConvergence, RM_QUAD_STATUS_NO_CONVERGENCE = 4, c"no_convergence";
    Divergent, RM_QUAD_STATUS_DIVERGENT = 5, c"divergent";
    EvaluationLimit, RM_QUAD_STATUS_EVALUATION_LIMIT = 6, c"evaluation_limit";
);
fn pair_of(key: u32) -> Option<Pair> {
    Pair::ALL.into_iter().find(|p| p.key() == key)
}
enum Failure<T> {
    Core(Error<T>),
    Argument {
        name: &'static str,
        reason: &'static str,
    },
}
impl<T> From<Error<T>> for Failure<T> {
    fn from(error: Error<T>) -> Self {
        Self::Core(error)
    }
}
fn error_code(kind: i32, name: &str, arguments: &[&str]) -> i32 {
    arguments
        .iter()
        .position(|&argument| argument == name)
        .and_then(|position| i32::try_from(position).ok())
        .map_or(kind, |position| kind + 256 * (position + 1))
}
// SAFETY contract: a non-null detail must be valid, aligned, writable and disjoint.
fn finish(result: Result<(), Fault>, detail: *mut RmQuadErrorDetail) -> i32 {
    let d = result
        .err()
        .unwrap_or_else(|| fault_at(0, "", "", &[]))
        .detail();
    if !detail.is_null() {
        // SAFETY: the calling export guarantees writable, disjoint detail storage.
        unsafe {
            detail.write(d);
        }
    }
    d.code
}
// SAFETY contract: non-null outputs must be valid, aligned, writable and disjoint.
unsafe fn guarded<T: Float, R>(
    nulls: &[(&'static str, bool)],
    arguments: &[&str],
    out: *mut R,
    call: impl FnOnce() -> Result<R, Failure<T>>,
) -> Result<(), Fault> {
    if let Some(name) = nulls
        .iter()
        .find_map(|&(name, null)| null.then_some(name))
        .or_else(|| out.is_null().then_some("out"))
    {
        return Err(fault_at(5, name, "the pointer is null", arguments));
    }
    match std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) {
        Ok(Ok(value)) => {
            // SAFETY: caller guarantees writable output; null was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        }
        Ok(Err(Failure::Core(e))) => Err(fault_of(&e, arguments)),
        Ok(Err(Failure::Argument { name, reason })) => Err(fault_at(3, name, reason, arguments)),
        Err(_) => Err(fault_at(
            6,
            "",
            "the library had an internal error",
            arguments,
        )),
    }
}
macro_rules! exports {
    ($($t:ty, $defaults:ident, $gl:ident, $gk:ident);* $(;)?) => { $(
        /// Writes the core default options. Null output returns kind 5 with its argument position.
        /// # Safety
        /// A non-null output must be aligned, writable and exclusively accessible.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $defaults(out: *mut RmQuadOptions<$t>) -> i32 {
            // SAFETY: output contract is forwarded to the shared guard.
            finish(unsafe { guarded::<$t, _>(&[], &[stringify!(out)], out, || {
                let o = Options::<$t>::default();
                Ok(RmQuadOptions { epsabs: o.epsabs, epsrel: o.epsrel, max_evaluations: o.max_evaluations })
            }) }, core::ptr::null_mut())
        }
        /// Applies Gauss-Legendre; writes output only on code 0, detail on every return.
        /// Null callback or output returns kind 5 with its position without calling f; context and detail may be null.
        /// # Safety
        /// Non-null outputs must be aligned, writable, exclusive and disjoint. The callback
        /// must accept this context and every sample, and must not unwind or invalidate outputs.
        /// `detail` is null or aligned and valid for a write of one struct, and does not
        /// overlap another argument; the library does not check overlap. Each thread or
        /// task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $gl(
            f: RmQuadFn<$t>, ctx: *mut c_void, a: $t, b: $t, n: u32,
            out: *mut $t, detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees output and callback contracts; guard checks nulls.
            finish(unsafe { guarded(&[(stringify!(f), f.is_none())], &[stringify!(f), stringify!(ctx), stringify!(a), stringify!(b), stringify!(n), stringify!(out)], out, || {
                ricemath_quad::gauss_legendre(|x| f.unwrap()(x, ctx), a, b, n).map_err(Failure::from)
            }) }, detail)
        }
        /// Applies Gauss-Kronrod; writes output only on code 0, detail on every return.
        /// Null callback or output returns kind 5 with its position without calling f; context and detail may be null.
        /// # Safety
        /// Non-null outputs must be aligned, writable, exclusive and disjoint. The callback
        /// must accept this context and every sample, and must not unwind or invalidate outputs.
        /// `detail` is null or aligned and valid for a write of one struct, and does not
        /// overlap another argument; the library does not check overlap. Each thread or
        /// task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $gk(
            f: RmQuadFn<$t>, ctx: *mut c_void, a: $t, b: $t, pair: u32,
            out: *mut RmQuadRule<$t>, detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: caller guarantees output and callback contracts; guard checks nulls.
            finish(unsafe { guarded(&[(stringify!(f), f.is_none())], &[stringify!(f), stringify!(ctx), stringify!(a), stringify!(b), stringify!(pair), stringify!(out)], out, || {
                let pair = pair_of(pair).ok_or(Failure::Argument { name: "pair", reason: "pair must be 1 to 6" })?;
                let r = ricemath_quad::gauss_kronrod(|x| f.unwrap()(x, ctx), a, b, pair)?;
                Ok(RmQuadRule { result: r.result, abserr: r.abserr, resabs: r.resabs,
                    resasc: r.resasc, evaluations: r.evaluations })
            }) }, detail)
        }
    )* };
}
exports!(
    f64, rm_quad_options_default, rm_quad_gauss_legendre, rm_quad_gauss_kronrod;
    f32, rm_quad_options_default_f32, rm_quad_gauss_legendre_f32, rm_quad_gauss_kronrod_f32;
);
// Select a stack workspace once for every adaptive QUADPACK boundary.
macro_rules! with_workspace {
    ($t:ty, $limit:expr, $work:ident, $call:expr) => {
        match $limit {
            50 => {
                let mut $work = ricemath_quad::Workspace::<$t, 50>::new();
                ($call).map_err(Failure::from)
            }
            200 => {
                let mut $work = ricemath_quad::Workspace::<$t, 200>::new();
                ($call).map_err(Failure::from)
            }
            1000 => {
                let mut $work = ricemath_quad::Workspace::<$t, 1000>::new();
                ($call).map_err(Failure::from)
            }
            _ => Err(Failure::Argument {
                name: "limit",
                reason: "limit must be 50, 200 or 1000",
            }),
        }
    };
}
macro_rules! adaptive_export {
    ($t:ty, $name:ident, ($($arg:ident: $ty:ty),*), |$f:ident, $o:ident| $call:expr) => {
        #[doc = concat!("Applies the core adaptive routine through `", stringify!($name), "`.")]
        /// Writes output only on code 0, including nonconverged results; detail on every return.
        /// Null callback, options or output returns kind 5 with its position before other validation. Context and detail
        /// may be null. Workspace limits must be 50, 200 or 1000; pairs must be 1 through 6.
        /// # Safety
        /// Options must be aligned and readable. Outputs must be aligned, writable, exclusive
        /// and disjoint from options. The callback must accept the context and all samples,
        /// and must not unwind or invalidate options or outputs.
        /// `detail` is null or aligned and valid for a write of one struct, and does not
        /// overlap another argument; the library does not check overlap. Each thread or
        /// task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmQuadFn<$t>, ctx: *mut c_void, $($arg: $ty,)*
            options: *const RmQuadOptions<$t>, out: *mut RmQuadIntegral<$t>,
            detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: caller supplies valid pointers and callback; guard checks nulls before use.
            finish(unsafe { guarded(&[(stringify!(f), f.is_none()), (stringify!(options), options.is_null())],
                &[stringify!(f), stringify!(ctx), $(stringify!($arg),)* stringify!(options), stringify!(out)], out, || {
                let input = &*options;
                let mut $o = Options::<$t>::default();
                $o.epsabs = input.epsabs;
                $o.epsrel = input.epsrel;
                $o.max_evaluations = input.max_evaluations;
                let $f = |x| f.unwrap()(x, ctx);
                ($call).map(RmQuadIntegral::from).map_err(Failure::from)
            }) }, detail)
        }
    };
}
macro_rules! adaptive_exports {
    ($t:ty, $qag:ident, $qags:ident, $qagi:ident, $tanh:ident, $exp:ident,
     $sinh:ident, $romberg:ident, $simpson:ident) => {
        adaptive_export!($t, $qag, (a: $t, b: $t, pair: u32, limit: u32), |f, o| {
            let pair = pair_of(pair).ok_or(Failure::Argument { name: "pair", reason: "pair must be 1 to 6" })?;
            with_workspace!($t, limit, w, ricemath_quad::qag(f, a, b, pair, &o, &mut w))
        });
        adaptive_export!($t, $qags, (a: $t, b: $t, limit: u32), |f, o|
            with_workspace!($t, limit, w, ricemath_quad::qags(f, a, b, &o, &mut w)));
        adaptive_export!($t, $qagi, (a: $t, b: $t, limit: u32), |f, o|
            with_workspace!($t, limit, w, ricemath_quad::qagi(f, a, b, &o, &mut w)));
        adaptive_export!($t, $tanh, (a: $t, b: $t), |f, o| ricemath_quad::tanh_sinh(f, a, b, &o));
        adaptive_export!($t, $exp, (a: $t, b: $t), |f, o| ricemath_quad::exp_sinh(f, a, b, &o));
        adaptive_export!($t, $sinh, (), |f, o| ricemath_quad::sinh_sinh(f, &o));
        adaptive_export!($t, $romberg, (a: $t, b: $t), |f, o| ricemath_quad::romberg(f, a, b, &o));
        adaptive_export!($t, $simpson, (a: $t, b: $t), |f, o| ricemath_quad::adaptive_simpson(f, a, b, &o));
    };
}
adaptive_exports!(
    f64,
    rm_quad_qag,
    rm_quad_qags,
    rm_quad_qagi,
    rm_quad_tanh_sinh,
    rm_quad_exp_sinh,
    rm_quad_sinh_sinh,
    rm_quad_romberg,
    rm_quad_adaptive_simpson
);
adaptive_exports!(
    f32,
    rm_quad_qag_f32,
    rm_quad_qags_f32,
    rm_quad_qagi_f32,
    rm_quad_tanh_sinh_f32,
    rm_quad_exp_sinh_f32,
    rm_quad_sinh_sinh_f32,
    rm_quad_romberg_f32,
    rm_quad_adaptive_simpson_f32
);
macro_rules! principal_value_exports {
    ($t:ty, $cpv:ident, $cpvi:ident) => {
        adaptive_export!($t, $cpv, (a: $t, b: $t, c: $t, limit: u32), |f, o|
            with_workspace!($t, limit, w, ricemath_quad::principal_value::cauchy_pv(f, a, b, c, &o, &mut w)));
        adaptive_export!($t, $cpvi, (c: $t, limit: u32), |f, o|
            with_workspace!($t, limit, w, ricemath_quad::principal_value::cauchy_pv_infinite(f, c, &o, &mut w)));
    };
}
principal_value_exports!(f64, rm_quad_cauchy_pv, rm_quad_cauchy_pv_infinite);
principal_value_exports!(f32, rm_quad_cauchy_pv_f32, rm_quad_cauchy_pv_infinite_f32);
macro_rules! oscillating_exports {
    ($t:ty, $osin:ident, $ocos:ident, $fsin:ident, $fcos:ident) => {
        adaptive_export!($t, $osin, (omega: $t), |f, o| ricemath_quad::ooura::ooura_sin(f, omega, &o));
        adaptive_export!($t, $ocos, (omega: $t), |f, o| ricemath_quad::ooura::ooura_cos(f, omega, &o));
        adaptive_export!($t, $fsin, (a: $t, b: $t, omega: $t), |f, o| ricemath_quad::filon::filon_sin(f, a, b, omega, &o));
        adaptive_export!($t, $fcos, (a: $t, b: $t, omega: $t), |f, o| ricemath_quad::filon::filon_cos(f, a, b, omega, &o));
    };
}
oscillating_exports!(
    f64,
    rm_quad_ooura_sin,
    rm_quad_ooura_cos,
    rm_quad_filon_sin,
    rm_quad_filon_cos
);
oscillating_exports!(
    f32,
    rm_quad_ooura_sin_f32,
    rm_quad_ooura_cos_f32,
    rm_quad_filon_sin_f32,
    rm_quad_filon_cos_f32
);
/// Callback of the multidimensional exports: the point, its length and the context.
pub type RmQuadFnN<T> = Option<unsafe extern "C" fn(x: *const T, n: usize, ctx: *mut c_void) -> T>;
macro_rules! simplex_export {
    ($t:ty, $name:ident, $dim:literal, $corners:literal, [$($extra:ident: $ety:ty),*],
     |$cb:ident, $v:ident| $call:expr) => {
        /// Integral over a triangle (2 values per corner) or tetrahedron (3 values per corner); `vertices`
        /// holds the corners row by row. Writes `*out` only on code 0; detail on every return.
        /// Null callback, vertices or output returns kind 5 with its position.
        /// # Safety
        /// `vertices` must hold corners times dimension values; `out` must be writable.
        /// The callback must accept the context and must not unwind.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmQuadFnN<$t>, ctx: *mut c_void, vertices: *const $t, $($extra: $ety,)*
            out: *mut $t, detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: caller supplies valid pointers and callback; guard checks nulls before use.
            finish(unsafe { guarded::<$t, $t>(&[("f", f.is_none()), ("vertices", vertices.is_null())],
                &["f", "ctx", "vertices", $(stringify!($extra),)* "out"], out, || {
                let flat = core::slice::from_raw_parts(vertices, $dim * $corners);
                let mut $v = [[<$t>::default(); $dim]; $corners];
                for (row, chunk) in $v.iter_mut().zip(flat.chunks_exact($dim)) {
                    row.copy_from_slice(chunk);
                }
                let $cb = |p: &[$t]| f.unwrap()(p.as_ptr(), p.len(), ctx);
                $call.map_err(Failure::from)
            }) }, detail)
        }
    };
}
macro_rules! cubature_exports {
    ($t:ty, $cub:ident, $tri_s:ident, $tet_s:ident, $tri_g:ident, $tet_g:ident) => {
        /// Adaptive Genz-Malik cubature on a box of 2 to 8 dimensions; `limit` is 25, 50 or 100 boxes.
        /// Writes output only on code 0; detail on every return. Null callback, bounds, options or output
        /// returns kind 5 with its position.
        /// # Safety
        /// `lower` and `upper` must hold `dimension` values; other pointers as for the adaptive exports.
        /// The callback must accept the context and must not unwind.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cub(
            f: RmQuadFnN<$t>, ctx: *mut c_void, dimension: u32, lower: *const $t, upper: *const $t,
            limit: u32, options: *const RmQuadOptions<$t>, out: *mut RmQuadIntegral<$t>,
            detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: caller supplies valid pointers and callback; guard checks nulls before use.
            finish(unsafe { guarded(&[("f", f.is_none()), ("lower", lower.is_null()),
                ("upper", upper.is_null()), ("options", options.is_null())],
                &["f", "ctx", "dimension", "lower", "upper", "limit", "options", "out"], out, || {
                let input = &*options;
                let mut o = Options::<$t>::default();
                o.epsabs = input.epsabs;
                o.epsrel = input.epsrel;
                o.max_evaluations = input.max_evaluations;
                let n = dimension as usize;
                if !(2..=ricemath_quad::cubature::MAX_DIMENSION).contains(&n) {
                    return Err(Failure::Argument { name: "dimension", reason: "dimension must be 2 to 8" });
                }
                let (lo, hi) = (core::slice::from_raw_parts(lower, n), core::slice::from_raw_parts(upper, n));
                let g = |p: &[$t]| f.unwrap()(p.as_ptr(), p.len(), ctx);
                macro_rules! run { ($k:expr) => {{
                    let mut boxes = [ricemath_quad::cubature::CubBox::<$t>::new(); $k];
                    ricemath_quad::cubature::cubature(g, lo, hi, &o, &mut boxes).map_err(Failure::from)
                }}; }
                match limit {
                    50 => run!(50),
                    100 => run!(100),
                    25 => run!(25),
                    _ => Err(Failure::Argument { name: "limit", reason: "limit must be 25, 50 or 100" }),
                }.map(RmQuadIntegral::from)
            }) }, detail)
        }
        simplex_export!($t, $tri_s, 2, 3, [], |cb, v|
            ricemath_quad::cubature::triangle_sym2(|x, y| cb(&[x, y]), v));
        simplex_export!($t, $tet_s, 3, 4, [], |cb, v|
            ricemath_quad::cubature::tetrahedron_sym2(|x, y, z| cb(&[x, y, z]), v));
        simplex_export!($t, $tri_g, 2, 3, [order: u32], |cb, v|
            ricemath_quad::cubature::triangle_gauss(|x, y| cb(&[x, y]), v, order));
        simplex_export!($t, $tet_g, 3, 4, [order: u32], |cb, v|
            ricemath_quad::cubature::tetrahedron_gauss(|x, y, z| cb(&[x, y, z]), v, order));
    };
}
cubature_exports!(
    f64,
    rm_quad_cubature,
    rm_quad_triangle_sym2,
    rm_quad_tetrahedron_sym2,
    rm_quad_triangle_gauss,
    rm_quad_tetrahedron_gauss
);
cubature_exports!(
    f32,
    rm_quad_cubature_f32,
    rm_quad_triangle_sym2_f32,
    rm_quad_tetrahedron_sym2_f32,
    rm_quad_triangle_gauss_f32,
    rm_quad_tetrahedron_gauss_f32
);
macro_rules! qagp_exports {
    ($($t:ty, $name:ident);* $(;)?) => { $(
        /// Applies QAGP with interior break points and a stack workspace.
        /// Writes output only on code 0; writes non-null detail on every return.
        /// Null callback, options, output, or points with npoints > 0 returns kind 5 with its position.
        /// Empty points are not read and may be null. Limits are 50, 200 or 1000.
        /// # Safety
        /// Points must hold npoints aligned, initialized, readable values in one allocation,
        /// with total size at most `isize::MAX`, valid for the call. Options must be aligned
        /// and readable. Outputs must be aligned, writable, exclusive and disjoint from
        /// inputs and each other. The callback must accept the context and every sample,
        /// and must not unwind or invalidate inputs or outputs.
        /// `detail` is null or aligned and valid for a write of one struct, and does not
        /// overlap another argument; the library does not check overlap. Each thread or
        /// task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            f: RmQuadFn<$t>, ctx: *mut c_void, a: $t, b: $t,
            points: *const $t, npoints: usize, limit: u32,
            options: *const RmQuadOptions<$t>, out: *mut RmQuadIntegral<$t>,
            detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            let call = || {
                // SAFETY: the guard checks null options; the caller guarantees readability.
                let input = unsafe { &*options };
                let mut o = Options::<$t>::default();
                o.epsabs = input.epsabs;
                o.epsrel = input.epsrel;
                o.max_evaluations = input.max_evaluations;
                with_workspace!($t, limit, w, {
                    // SAFETY: the guard checks nonempty points; caller guarantees slice validity.
                    let points = unsafe { array_slice(points, npoints) };
                    let f = |x| {
                        // SAFETY: the guard checks f; caller guarantees its context and samples.
                        unsafe { f.unwrap()(x, ctx) }
                    };
                    ricemath_quad::qags::qagp(f, a, b, points, &o, &mut w)
                        .map(RmQuadIntegral::from)
                })
            };
            // SAFETY: caller guarantees output validity; guard checks nulls before calling.
            finish(unsafe { guarded(&[(stringify!(f), f.is_none()), (stringify!(points), npoints > 0 && points.is_null()),
                (stringify!(options), options.is_null())],
                &[stringify!(f), stringify!(ctx), stringify!(a), stringify!(b), stringify!(points),
                  stringify!(npoints), stringify!(limit), stringify!(options), stringify!(out)], out, call) }, detail)
        }
    )* };
}
qagp_exports!(f64, rm_quad_qagp; f32, rm_quad_qagp_f32);
// SAFETY contract: for n > 0, data spans n aligned, initialized, readable values
// in one allocation, with total size at most isize::MAX; it stays valid for 'a.
unsafe fn array_slice<'a, T>(data: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: the caller guarantees the slice requirements for nonempty arrays.
        unsafe { core::slice::from_raw_parts(data, n) }
    }
}
macro_rules! array_export {
    ($t:ty, $name:ident, [$($array:ident),+], ($($arg:ident: $ty:ty),*), $result:ty, $call:expr) => {
        #[doc = concat!("Applies the core array routine through `", stringify!($name), "`.")]
        /// Writes output only on code 0 and detail on every return when non-null.
        /// Null arrays with n > 0 or a null output return kind 5 with its position. Empty arrays are not read.
        /// # Safety
        /// Each array must hold n aligned, initialized, readable values in one allocation,
        /// with total size at most `isize::MAX`, and remain valid throughout the call.
        /// For n = 0 arrays may be null. Non-null outputs must be aligned, writable,
        /// exclusively accessible and disjoint from each other and the arrays.
        /// `detail` is null or aligned and valid for a write of one struct, and does not
        /// overlap another argument; the library does not check overlap. Each thread or
        /// task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($array: *const $t,)+ n: usize, $($arg: $ty,)*
            out: *mut $result, detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: caller supplies valid arrays and outputs; guard checks nulls
            // before constructing slices, and empty arrays never dereference pointers.
            finish(unsafe { guarded(&[$((stringify!($array), n > 0 && $array.is_null())),+],
                &[$(stringify!($array),)+ stringify!(n), $(stringify!($arg),)* stringify!(out)], out, || {
                $(let $array = array_slice($array, n);)+
                ($call).map_err(Failure::from)
            }) }, detail)
        }
    };
}
macro_rules! array_exports {
    ($t:ty, $trap:ident, $trap_x:ident, $simp:ident, $eps:ident) => {
        array_export!($t, $trap, [y], (dx: $t), $t,
            ricemath_quad::sampled::trapezoid(y, dx));
        array_export!($t, $trap_x, [x, y], (), $t,
            ricemath_quad::sampled::trapezoid_x(x, y));
        array_export!($t, $simp, [y], (dx: $t), $t,
            ricemath_quad::sampled::simpson(y, dx));
        array_export!($t, $eps, [terms], (), RmQuadExtrapolation<$t>, {
            let (&first, rest) = terms.split_first().ok_or(Failure::Argument {
                name: "n", reason: "at least one term is required",
            })?;
            let mut table = ricemath_quad::extrapolation::EpsilonTable::<$t>::new();
            let mut result = table.push(first);
            for &term in rest { result = table.push(term); }
            Ok::<_, Failure<$t>>(RmQuadExtrapolation { value: result.value, abserr: result.abserr })
        });
    };
}
array_exports!(
    f64,
    rm_quad_trapezoid,
    rm_quad_trapezoid_x,
    rm_quad_simpson,
    rm_quad_epsilon_limit
);
array_exports!(
    f32,
    rm_quad_trapezoid_f32,
    rm_quad_trapezoid_x_f32,
    rm_quad_simpson_f32,
    rm_quad_epsilon_limit_f32
);
// SAFETY contract: for n > 0, data spans n aligned, writable values in one allocation,
// exclusive for the call, at most isize::MAX bytes.
unsafe fn array_slice_mut<'a, T>(data: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        &mut []
    } else {
        // SAFETY: the caller guarantees the slice requirements for nonempty arrays.
        unsafe { core::slice::from_raw_parts_mut(data, n) }
    }
}
/// Export that fills a caller buffer `buf` of `n_out` values; the guard needs a dummy output.
macro_rules! fill_export {
    ($t:ty, $name:ident, [$($array:ident),*], ($($arg:ident: $ty:ty),*), $len:expr, $call:expr) => {
        #[doc = concat!("Fills a caller buffer through `", stringify!($name), "`.")]
        /// Writes the buffer only on code 0; detail is set on every return when non-null.
        /// # Safety
        /// Each input array holds n readable values; `buf` holds the number of values the
        /// call documents (n, or n * n for covariances) and is writable and disjoint from
        /// the inputs. `detail` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($array: *const $t,)* n: usize, $($arg: $ty,)* buf: *mut $t,
            detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            let mut unit = ();
            // SAFETY: arrays and buffer are checked for null before slices are built.
            finish(unsafe { guarded(&[$((stringify!($array), n > 0 && $array.is_null()),)*
                ("buf", n > 0 && buf.is_null())],
                &[$(stringify!($array),)* stringify!(n), $(stringify!($arg),)* stringify!(buf)],
                core::ptr::addr_of_mut!(unit), || {
                $(let $array = array_slice($array, n);)*
                let buf = array_slice_mut(buf, ($len)(n));
                ($call(buf)).map_err(Failure::from)
            }) }, detail)
        }
    };
}
macro_rules! unc_export {
    ($t:ty, $name:ident, [$($array:ident),+], ($($arg:ident: $ty:ty),*), $call:expr) => {
        #[doc = concat!("Sampled integral with uncertainty through `", stringify!($name), "`.")]
        /// Writes output only on code 0 and detail on every return when non-null.
        /// # Safety
        /// Each array holds n readable values (`cov` holds n * n); `out` and `detail` are
        /// null or valid for one write and disjoint from the arrays.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($array: *const $t,)+ n: usize, $($arg: $ty,)*
            out: *mut RmQuadUncertain<$t>, detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            // SAFETY: arrays are checked for null before slices are built.
            finish(unsafe { guarded(&[$((stringify!($array), n > 0 && $array.is_null())),+],
                &[$(stringify!($array),)+ stringify!(n), $(stringify!($arg),)* stringify!(out)], out, || {
                $(let $array = array_slice($array, n);)+
                ($call).map(|(value, uncertainty)| RmQuadUncertain { value, uncertainty })
                    .map_err(Failure::from)
            }) }, detail)
        }
    };
}
macro_rules! sampled_exports {
    ($t:ty, $wt:ident, $cte:ident, $ct:ident, $ws:ident, $sx:ident, $cs:ident, $wb:ident,
     $tu:ident, $com:ident, $txy:ident, $peak:ident) => {
        fill_export!($t, $wt, [x], (), |n| n, |b: &mut [$t]| sm_core::weights_trapezoid_x(x, b));
        fill_export!($t, $cte, [x, y], (), |n| n, |b: &mut [$t]| sm_core::cumulative_trapezoid_x(x, y, b));
        fill_export!($t, $ct, [y], (dx: $t), |n| n, |b: &mut [$t]| sm_core::cumulative_trapezoid(y, dx, b));
        fill_export!($t, $ws, [x], (), |n| n, |b: &mut [$t]| sm_core::weights_simpson_x(x, b));
        fill_export!($t, $cs, [x, y], (), |n| n, |b: &mut [$t]| sm_core::cumulative_simpson_x(x, y, b));
        fill_export!($t, $wb, [x], (a: $t, b_: $t), |n| n, |b: &mut [$t]| sm_core::weights_between(x, a, b_, b));
        array_export!($t, $sx, [x, y], (), $t, sm_core::simpson_x(x, y));
        unc_export!($t, $tu, [x, y, u_y], (), sm_core::trapezoid_x_u(x, y, u_y));
        unc_export!($t, $txy, [x, u_x, y, u_y], (), sm_core::trapezoid_xy_u(x, u_x, y, u_y));
        unc_export!($t, $com, [weights, y, u_y], (u_common: $t),
            sm_core::integral_u_with_common(weights, y, u_y, u_common));
        unc_export!($t, $peak, [x, y, u_y], (i_start: usize, i_end: usize, n_base: usize),
            sm_core::peak_area_with_baseline(x, y, u_y, i_start, i_end, n_base));
    };
}
macro_rules! sampled_extra_exports {
    ($t:ty, $su:ident, $cov:ident) => {
        /// Simpson integral with uncertainty; `work` holds n writable values of scratch.
        /// Writes output only on code 0 and detail on every return when non-null.
        /// # Safety
        /// Arrays hold n readable values, `work` n writable values; `out` and `detail`
        /// are null or valid for one write; no argument overlaps another.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $su(
            x: *const $t,
            y: *const $t,
            u_y: *const $t,
            n: usize,
            work: *mut $t,
            out: *mut RmQuadUncertain<$t>,
            detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            finish(
                // SAFETY: pointers are checked for null before slices are built.
                unsafe {
                    guarded(
                        &[
                            ("x", n > 0 && x.is_null()),
                            ("y", n > 0 && y.is_null()),
                            ("u_y", n > 0 && u_y.is_null()),
                            ("work", n > 0 && work.is_null()),
                        ],
                        &["x", "y", "u_y", "n", "work", "out"],
                        out,
                        || {
                            sm_core::simpson_x_u(
                                array_slice(x, n),
                                array_slice(y, n),
                                array_slice(u_y, n),
                                array_slice_mut(work, n),
                            )
                            .map(|(value, uncertainty)| RmQuadUncertain { value, uncertainty })
                            .map_err(Failure::from)
                        },
                    )
                },
                detail,
            )
        }
        /// Integral with correlated uncertainty; `cov` holds n * n values, row by row.
        /// Writes output only on code 0 and detail on every return when non-null.
        /// # Safety
        /// `weights` and `y` hold n readable values, `cov` n * n; `out` and `detail`
        /// are null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $cov(
            weights: *const $t,
            y: *const $t,
            cov: *const $t,
            n: usize,
            out: *mut RmQuadUncertain<$t>,
            detail: *mut RmQuadErrorDetail,
        ) -> i32 {
            let nn = n.checked_mul(n);
            finish(
                // SAFETY: pointers are checked for null before slices are built.
                unsafe {
                    guarded(
                        &[
                            ("weights", n > 0 && weights.is_null()),
                            ("y", n > 0 && y.is_null()),
                            ("cov", n > 0 && cov.is_null()),
                        ],
                        &["weights", "y", "cov", "n", "out"],
                        out,
                        || {
                            let nn = nn.ok_or(Failure::Argument {
                                name: "n",
                                reason: "n * n overflows",
                            })?;
                            sm_core::integral_u_cov(
                                array_slice(weights, n),
                                array_slice(y, n),
                                array_slice(cov, nn),
                            )
                            .map(|(value, uncertainty)| RmQuadUncertain { value, uncertainty })
                            .map_err(Failure::from)
                        },
                    )
                },
                detail,
            )
        }
    };
}
use ricemath_quad::sampled as sm_core;
sampled_exports!(
    f64,
    rm_quad_weights_trapezoid_x,
    rm_quad_cumulative_trapezoid_x,
    rm_quad_cumulative_trapezoid,
    rm_quad_weights_simpson_x,
    rm_quad_simpson_x,
    rm_quad_cumulative_simpson_x,
    rm_quad_weights_between,
    rm_quad_trapezoid_x_u,
    rm_quad_integral_u_with_common,
    rm_quad_trapezoid_xy_u,
    rm_quad_peak_area_with_baseline
);
sampled_exports!(
    f32,
    rm_quad_weights_trapezoid_x_f32,
    rm_quad_cumulative_trapezoid_x_f32,
    rm_quad_cumulative_trapezoid_f32,
    rm_quad_weights_simpson_x_f32,
    rm_quad_simpson_x_f32,
    rm_quad_cumulative_simpson_x_f32,
    rm_quad_weights_between_f32,
    rm_quad_trapezoid_x_u_f32,
    rm_quad_integral_u_with_common_f32,
    rm_quad_trapezoid_xy_u_f32,
    rm_quad_peak_area_with_baseline_f32
);
sampled_extra_exports!(f64, rm_quad_simpson_x_u, rm_quad_integral_u_cov);
sampled_extra_exports!(f32, rm_quad_simpson_x_u_f32, rm_quad_integral_u_cov_f32);
/// Returns the number of supported Gauss-Legendre orders.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_gauss_legendre_order_count() -> u32 {
    u32::try_from(ricemath_quad::GAUSS_LEGENDRE_ORDERS.len()).unwrap_or(u32::MAX)
}
/// Returns the order at index, or zero if the index is outside the list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_gauss_legendre_order(index: u32) -> u32 {
    ricemath_quad::GAUSS_LEGENDRE_ORDERS
        .get(index as usize)
        .copied()
        .unwrap_or(0)
}
/// Returns the Kronrod point count for pair keys 1 through 6, or zero otherwise.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_pair_points(pair: u32) -> u32 {
    pair_of(pair).map_or(0, Pair::kronrod_points)
}
/// Returns a static NUL-terminated return-code name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_code_name(code: i32) -> *const c_char {
    match code {
        RM_QUAD_OK => c"ok",
        RM_QUAD_NON_FINITE_VALUE => c"non_finite_value",
        RM_QUAD_INVALID_INPUT => c"invalid_input",
        RM_QUAD_NULL_POINTER => c"null_pointer",
        RM_QUAD_PANIC => c"panic",
        RM_QUAD_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Extracts the error kind from a stateless return code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static NUL-terminated name for the kind in a return code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_error_kind_name(code: i32) -> *const c_char {
    rm_quad_code_name(rm_quad_error_kind(code))
}
/// Returns the core version as static NUL-terminated text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_quad_version() -> *const c_char {
    static VERSION: [u8; ricemath_quad::VERSION.len() + 1] = {
        let mut bytes = [0; ricemath_quad::VERSION.len() + 1];
        let mut source = ricemath_quad::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut bytes;
        while let ([byte, source_rest @ ..], [slot, target_rest @ ..]) = (source, target) {
            *slot = *byte;
            source = source_rest;
            target = target_rest;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[rustfmt::skip]
    fn dirty_detail() -> RmQuadErrorDetail {
        RmQuadErrorDetail { code: -1, set: u32::MAX, expected: u64::MAX, found: u64::MAX,
            index: u64::MAX, expected_value: -1.0, found_value: -1.0, field: [1; 32], reason: [1; 128] }
    }

    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr::null_mut,
    };
    use ricemath_quad::{gauss_kronrod as gk_core, gauss_legendre as gl_core};
    fn assert_detail_text<const N: usize>(actual: [c_char; N], expected: &str) {
        let bytes = actual.map(|byte| u8::from_ne_bytes(byte.to_ne_bytes()));
        let (text, padding) = bytes.split_at(expected.len());
        assert_eq!(core::str::from_utf8(text), Ok(expected));
        assert!(padding.iter().all(|&byte| byte == 0));
        assert_ne!(padding, []);
    }

    fn assert_unused_detail_numbers(detail: &RmQuadErrorDetail) {
        assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
        if detail.set == 0 {
            assert_eq!(detail.expected_value.to_bits(), 0);
            assert_eq!(detail.found_value.to_bits(), 0);
        }
    }

    #[test]
    fn error_detail_layout() {
        assert_eq!(size_of::<RmQuadErrorDetail>(), 208);
        assert_eq!(offset_of!(RmQuadErrorDetail, code), 0);
        assert_eq!(offset_of!(RmQuadErrorDetail, set), 4);
        assert_eq!(offset_of!(RmQuadErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmQuadErrorDetail, found), 16);
        assert_eq!(offset_of!(RmQuadErrorDetail, index), 24);
        assert_eq!(offset_of!(RmQuadErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmQuadErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmQuadErrorDetail, field), 48);
        assert_eq!(offset_of!(RmQuadErrorDetail, reason), 80);
        assert_eq!(RM_QUAD_DETAIL_EXPECTED, 1);
        assert_eq!(RM_QUAD_DETAIL_FOUND, 2);
        assert_eq!(RM_QUAD_DETAIL_INDEX, 4);
        assert_eq!(RM_QUAD_DETAIL_EXPECTED_VALUE, 8);
        assert_eq!(RM_QUAD_DETAIL_FOUND_VALUE, 16);
    }

    #[test]
    fn core_fault_details() {
        let names = ["f", "ctx", "a", "b", "pair", "limit", "options", "out"];
        let detail = fault_of(
            &Error::<f64>::NonFiniteValue {
                x: 0.5,
                value: f64::INFINITY,
            },
            &names,
        )
        .detail();
        assert_eq!((detail.code, detail.set), (258, 24));
        assert_detail_text(detail.field, "f");
        assert_detail_text(detail.reason, "");
        assert_eq!(detail.expected_value.to_bits(), 0.5_f64.to_bits());
        assert_eq!(detail.found_value.to_bits(), f64::INFINITY.to_bits());
        assert_unused_detail_numbers(&detail);
        let detail = fault_of(
            &Error::<f32>::NonFiniteValue {
                x: 0.1,
                value: f32::NAN,
            },
            &names,
        )
        .detail();
        assert_eq!((detail.code, detail.set), (258, 24));
        assert_eq!(
            detail.expected_value.to_bits(),
            f64::from(0.1_f32).to_bits()
        );
        assert!(detail.found_value.is_nan());
        assert_detail_text(detail.field, "f");
        assert_detail_text(detail.reason, "");
        assert_unused_detail_numbers(&detail);
        let detail = fault_of(
            &Error::<f64>::InvalidInput {
                reason: "the limits must be finite",
            },
            &names,
        )
        .detail();
        assert_eq!((detail.code, detail.set), (3, 0));
        assert_detail_text(detail.field, "");
        assert_detail_text(detail.reason, "the limits must be finite");
        assert_unused_detail_numbers(&detail);
        let detail = fault_of(
            &Error::<f64>::NonFiniteValue {
                x: -0.0,
                value: f64::NEG_INFINITY,
            },
            &[],
        )
        .detail();
        assert_eq!(detail.code, 2);
        assert_eq!(detail.expected_value.to_bits(), (-0.0_f64).to_bits());
        assert_eq!(detail.found_value.to_bits(), f64::NEG_INFINITY.to_bits());
    }

    #[test]
    fn argument_fault_details() {
        let names = ["f", "ctx", "a", "b", "pair", "limit", "options", "out"];
        for (kind, field, reason, code) in [
            (3, "limit", "limit must be 50, 200 or 1000", 1539),
            (3, "pair", "pair must be 1 to 6", 1283),
            (5, "options", "the pointer is null", 1797),
            (5, "out", "the pointer is null", 2053),
            (6, "", "the library had an internal error", 6),
        ] {
            let detail = fault_at(kind, field, reason, &names).detail();
            assert_eq!((detail.code, detail.set), (code, 0));
            assert_detail_text(detail.field, field);
            assert_detail_text(detail.reason, reason);
            assert_unused_detail_numbers(&detail);
        }
        let names = ["terms", "n", "out"];
        for (field, reason, code) in [
            ("n", "at least one term is required", 515),
            ("pair", "pair must be 1 to 6", 3),
        ] {
            let detail = fault_at(3, field, reason, &names).detail();
            assert_eq!((detail.code, detail.set), (code, 0));
            assert_detail_text(detail.field, field);
            assert_detail_text(detail.reason, reason);
            assert_unused_detail_numbers(&detail);
        }
        assert_eq!(fault_at(6, "", "", &[""]).detail().code, 6);
    }

    #[test]
    fn fault_text_is_terminated_and_utf8() {
        const PREFIX: &str = "123456789012345678901234567890";
        for field in [
            "1234567890123456789012345678901",
            "12345678901234567890123456789012",
            "1234567890123456789012345678901234567890",
        ] {
            let detail = fault_at(3, field, "", &[]).detail();
            assert_detail_text(detail.field, "1234567890123456789012345678901");
        }
        let detail = fault_at(3, "123456789012345678901234567890é", "", &[]).detail();
        assert_detail_text(detail.field, PREFIX);
        let detail = fault_at(
            3,
            "",
            concat!(
                "1234567890123456789012345678901234567890123456789012345678901234567890",
                "123456789012345678901234567890123456789012345678901234567890",
            ),
            &[],
        )
        .detail();
        assert_detail_text(
            detail.reason,
            concat!(
                "1234567890123456789012345678901234567890123456789012345678901234567890",
                "123456789012345678901234567890123456789012345678901234567",
            ),
        );
        let detail = fault_at(3, "é", "é", &[]).detail();
        assert_detail_text(detail.field, "é");
        assert_detail_text(detail.reason, "é");
    }

    #[rustfmt::skip]
    macro_rules! detail_contract {
        ($name:ident, $t:ty, $qags:ident, $qag:ident, $eps:ident, $gl:ident, $trap:ident) => {
            #[test]
            fn $name() {
                unsafe extern "C" fn identity(x: $t, _: *mut c_void) -> $t { x }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t { <$t>::NAN }
                let defaults = Options::<$t>::default();
                let o = RmQuadOptions { epsabs: defaults.epsabs, epsrel: defaults.epsrel, max_evaluations: defaults.max_evaluations };
                let mut out = RmQuadIntegral::<$t>::default(); let saved = out; let mut scalar = -9.0;
                let mut extrapolation = RmQuadExtrapolation::<$t>::default();
                let x = [0.0]; let core = gl_core(|x: $t| x, 0.0, 1.0, 21).unwrap_err();
                let Error::InvalidInput { reason: order_reason } = core else { panic!() };
                for (case, code, field, reason) in [
                    (0, 1283, "limit", "limit must be 50, 200 or 1000"),
                    (1, 1283, "pair", "pair must be 1 to 6"),
                    (2, 515, "n", "at least one term is required"),
                    (3, 3, "", order_reason),
                    (4, 1797, "out", "the pointer is null"),
                    (5, 261, "f", "the pointer is null"),
                    (6, 517, "y", "the pointer is null"),
                    (7, 258, "f", ""),
                ] {
                    let mut d = dirty_detail();
                    for detail in [core::ptr::from_mut(&mut d), null_mut()] {
                        let got = match case {
                            // SAFETY: all objects are live and disjoint; nulls are checked before use.
                            0 => unsafe { $qags(Some(identity), null_mut(), 0.0, 1.0, 51, &o, &mut out, detail) },
                            // SAFETY: invalid pair is checked before calling the callback.
                            1 => unsafe { $qag(Some(identity), null_mut(), 0.0, 1.0, 0, 50, &o, &mut out, detail) },
                            // SAFETY: empty terms are not read; outputs are disjoint.
                            2 => unsafe { $eps(core::ptr::null(), 0, &mut extrapolation, detail) },
                            // SAFETY: callback accepts its context; outputs are live and disjoint.
                            3 => unsafe { $gl(Some(identity), null_mut(), 0.0, 1.0, 21, &mut scalar, detail) },
                            // SAFETY: null output is rejected before callback evaluation.
                            4 => unsafe { $qags(Some(identity), null_mut(), 0.0, 1.0, 50, &o, null_mut(), detail) },
                            // SAFETY: null callback is rejected before evaluation.
                            5 => unsafe { $qags(None, null_mut(), 0.0, 1.0, 50, &o, &mut out, detail) },
                            // SAFETY: null y is rejected before reading arrays; outputs are disjoint.
                            6 => unsafe { $trap(x.as_ptr(), core::ptr::null(), 1, &mut scalar, detail) },
                            // SAFETY: callback never unwinds and outputs are live and disjoint.
                            _ => unsafe { $qags(Some(nan), null_mut(), 0.0, 1.0, 50, &o, &mut out, detail) },
                        };
                        assert_eq!(got, code); assert_eq!((out, scalar), (saved, -9.0));
                        assert_eq!(extrapolation, RmQuadExtrapolation::default());
                    }
                    assert_eq!((d.code, d.set), (code, if case == 7 { 24 } else { 0 }));
                    assert_detail_text(d.field, field); assert_detail_text(d.reason, reason);
                    assert_unused_detail_numbers(&d);
                    if case == 7 {
                        let error = ricemath_quad::qags(|_: $t| <$t>::NAN, 0.0, 1.0,
                            &Options::default(), &mut ricemath_quad::Workspace::<$t, 50>::new()).unwrap_err();
                        let Error::NonFiniteValue { x, .. } = error else { panic!() };
                        assert_eq!(d.expected_value.to_bits(), x.to_f64().to_bits()); assert!(d.found_value.is_nan());
                    }
                    // SAFETY: callback accepts the null context; local outputs are disjoint.
                    let code = unsafe { $qags(Some(identity), null_mut(), 0.0, 1.0, 50, &o, &mut out, &mut d) };
                    assert_eq!(code, 0); assert_eq!(d, fault_at(0, "", "", &[]).detail());
                    out = saved;
                }
                let barrier = std::sync::Barrier::new(4);
                std::thread::scope(|scope| {
                    for (case, code, field) in [(0, 1283, "limit"), (1, 1283, "pair"),
                        (2, 1797, "out"), (3, 515, "n")] {
                        let barrier = &barrier;
                        scope.spawn(move || {
                            let mut d = dirty_detail(); let mut out = RmQuadIntegral::<$t>::default();
                            let mut extrapolation = RmQuadExtrapolation::<$t>::default();
                            let got = match case {
                                // SAFETY: each thread owns its outputs; invalid limit prevents callback use.
                                0 => unsafe { $qags( Some(identity), null_mut(), 0.0, 1.0, 51, &o, &mut out, &mut d) },
                                // SAFETY: each thread owns its outputs; invalid pair prevents callback use.
                                1 => unsafe { $qag( Some(identity), null_mut(), 0.0, 1.0, 0, 50, &o, &mut out, &mut d) },
                                // SAFETY: null output is checked before evaluation; detail is thread-local.
                                2 => unsafe { $qags( Some(identity), null_mut(), 0.0, 1.0, 50, &o, null_mut(), &mut d) },
                                // SAFETY: empty terms are not read; detail and output are thread-local.
                                _ => unsafe { $eps(core::ptr::null(), 0, &mut extrapolation, &mut d) },
                            };
                            barrier.wait(); assert_eq!((got, d.code), (code, code));
                            assert_detail_text(d.field, field);
                        });
                    }
                });
            }
        };
    }
    #[rustfmt::skip]
    detail_contract!(details_f64, f64, rm_quad_qags, rm_quad_qag, rm_quad_epsilon_limit, rm_quad_gauss_legendre, rm_quad_trapezoid_x);
    #[rustfmt::skip]
    detail_contract!(details_f32, f32, rm_quad_qags_f32, rm_quad_qag_f32, rm_quad_epsilon_limit_f32, rm_quad_gauss_legendre_f32, rm_quad_trapezoid_x_f32);
    macro_rules! precision_tests {
        ($($name:ident, $t:ty, $gl:ident, $gk:ident, $default:ident, $layout:expr);* $(;)?) => { $(
            mod $name {
                use super::*;
                use super::{$default as defaults, $gk as gk, $gl as gl};
                unsafe extern "C" fn lorentz(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: tests supply an exclusive live counter.
                    unsafe { *ctx.cast::<u32>() += 1; }
                    1.0 / (1.0 + x * x)
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t { <$t>::NAN }
                fn integrand(x: $t) -> $t { 1.0 / (1.0 + x * x) }

                fn check_rules(v: &mut $t, r: &mut RmQuadRule<$t>, d: &mut RmQuadErrorDetail) -> $t {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    let f: RmQuadFn<$t> = Some(lorentz);
                    let mut o = RmQuadOptions::<$t>::default();
                    // SAFETY: live exclusive outputs, matching context; callbacks never unwind.
                    unsafe {
                        assert_eq!(defaults(&mut o), 0);
                        assert_eq!(defaults(null_mut()), 261);
                        let e = Options::<$t>::default();
                        assert_eq!(o.epsabs.to_bits(), e.epsabs.to_bits());
                        assert_eq!(o.epsrel.to_bits(), e.epsrel.to_bits());
                        assert_eq!(o.max_evaluations, e.max_evaluations);
                        assert_eq!(gl(f, ctx, 0.0, 1.0, 10, v, d), 0);
                        let e = gl_core(integrand, 0.0, 1.0, 10).unwrap();
                        assert_eq!(v.to_bits(), e.to_bits());
                        assert_eq!(count, 10);
                        assert_eq!(d.code, 0);
                        assert_unused_detail_numbers(d);
                        assert_eq!(d.reason, [0; 128]);
                        for p in Pair::ALL {
                            count = 0;
                            assert_eq!(gk(f, ctx, 0.0, 1.0, p.key(), r, d), 0);
                            let e = gk_core(integrand, 0.0, 1.0, p).unwrap();
                            assert_eq!(r.result.to_bits(), e.result.to_bits());
                            assert_eq!(r.abserr.to_bits(), e.abserr.to_bits());
                            assert_eq!(r.resabs.to_bits(), e.resabs.to_bits());
                            assert_eq!(r.resasc.to_bits(), e.resasc.to_bits());
                            assert_eq!((r.evaluations, count), (e.evaluations, e.evaluations));
                        }
                        e
                    }
                }

                fn check_errors(v: &mut $t, r: &mut RmQuadRule<$t>, d: &mut RmQuadErrorDetail, e: $t) {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    let f: RmQuadFn<$t> = Some(lorentz);
                    let saved = (*v, *r);
                    // SAFETY: live exclusive outputs, matching context; callbacks never unwind.
                    unsafe {
                        for (cb, code) in [(None, 261), (f, 1541)] {
                            assert_eq!(gl(cb, ctx, 0.0, 1.0, 10, null_mut(), d), code);
                            assert_eq!(d.code, code);
                            assert_eq!(gk(cb, ctx, 0.0, 1.0, 1, null_mut(), d), code);
                            assert_eq!(d.code, code);
                        }
                        assert_eq!(gl(None, ctx, 0.0, 1.0, 10, v, d), 261);
                        assert_eq!(gk(None, ctx, 0.0, 1.0, 1, r, d), 261);
                        assert_eq!(gl(f, ctx, 0.0, 1.0, 21, v, d), 3);
                        let err = gl_core(integrand, 0.0, 1.0, 21).unwrap_err();
                        assert_reason!(d, err);
                        for p in [0, 7] {
                            assert_eq!(gk(f, ctx, 0.0, 1.0, p, r, d), 1283);
                            assert_eq!(d.code, 1283);
                            assert_eq!(d.reason, detail_text("pair must be 1 to 6"));
                        }
                        assert_eq!(gk(f, ctx, <$t>::NAN, 1.0, 1, r, d), 3);
                        let err = gk_core(integrand, <$t>::NAN, 1.0, Pair::Gk15).unwrap_err();
                        assert_reason!(d, err);
                        assert_eq!((*v, *r), saved);
                        assert_eq!(count, 0);
                        assert_eq!(gl(Some(nan), null_mut(), 0.0, 1.0, 10, v, d), 258);
                        let err = gl_core(|_: $t| <$t>::NAN, 0.0, 1.0, 10).unwrap_err();
                        let Error::NonFiniteValue { x, .. } = err else { panic!() };
                        assert_eq!(d.expected_value.to_bits(), x.to_f64().to_bits());
                        assert_eq!(d.code, 258);
                        assert!(d.found_value.is_nan());
                        assert_eq!(gl(Some(nan), null_mut(), 0.0, 1.0, 10, v, null_mut()), 258);
                        assert_eq!(*v, saved.0);
                        assert_eq!(finish(guarded::<$t, _>(&[], &[], v, || panic!("guard probe")), d), 6);
                        assert_eq!((*v, d.code), (saved.0, 6));
                        assert_unused_detail_numbers(d);
                        assert_detail_text(d.field, "");
                        assert_detail_text(d.reason, "the library had an internal error");
                        assert_eq!(gl(f, ctx, 0.0, 1.0, 10, v, null_mut()), 0);
                        assert_eq!(v.to_bits(), e.to_bits());
                        assert_eq!(gk(f, ctx, 0.0, 1.0, 1, r, null_mut()), 0);
                    }
                }

                pub(super) fn run() {
                    let mut v = -9.0;
                    let mut r = RmQuadRule::<$t>::default();
                    let mut d = dirty_detail();
                    let e = check_rules(&mut v, &mut r, &mut d);
                    check_errors(&mut v, &mut r, &mut d, e);
                    assert_eq!([
                        size_of::<RmQuadOptions<$t>>(), offset_of!(RmQuadOptions<$t>, max_evaluations),
                        size_of::<RmQuadIntegral<$t>>(), offset_of!(RmQuadIntegral<$t>, evaluations),
                        offset_of!(RmQuadIntegral<$t>, steps), offset_of!(RmQuadIntegral<$t>, status),
                        size_of::<RmQuadRule<$t>>(), offset_of!(RmQuadRule<$t>, evaluations),
                        size_of::<RmQuadExtrapolation<$t>>(), size_of::<RmQuadErrorDetail>(),
                        offset_of!(RmQuadErrorDetail, expected_value), offset_of!(RmQuadErrorDetail, found_value),
                        offset_of!(RmQuadErrorDetail, reason),
                    ], $layout);
                }
            }
            #[test]
            fn $name() {
                $name::run();
            }
        )* };
    }
    macro_rules! assert_reason {
        ($d:ident, $err:ident) => {
            let Error::InvalidInput { reason } = $err else {
                panic!()
            };
            assert_eq!(($d.code, $d.reason), (3, detail_text(reason)));
        };
    }
    precision_tests!(
        f64_contract, f64, rm_quad_gauss_legendre, rm_quad_gauss_kronrod,
        rm_quad_options_default, [24,16,32,16,20,24,40,32,16,208,32,40,80];
        f32_contract, f32, rm_quad_gauss_legendre_f32, rm_quad_gauss_kronrod_f32,
        rm_quad_options_default_f32, [12,8,20,8,12,16,20,16,8,208,32,40,80];
    );
    macro_rules! adaptive_tests {
        ($name:ident, $t:ty, $qag:ident, $qags:ident, $qagi:ident, $tanh:ident,
         $exp:ident, $sinh:ident, $romberg:ident, $simpson:ident) => {
            mod $name {
                use super::*;
                use ricemath_quad::{
                    Workspace, adaptive_simpson, exp_sinh, qag, qagi, qags, romberg, sinh_sinh,
                    tanh_sinh,
                };
                unsafe extern "C" fn lorentz(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: the test passes a live exclusive counter.
                    unsafe {
                        *ctx.cast::<u32>() += 1;
                    }
                    1.0 / (1.0 + x * x)
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                fn integrand(x: $t) -> $t {
                    1.0 / (1.0 + x * x)
                }
                fn core_call(
                    i: usize,
                    a: $t,
                    b: $t,
                    o: &Options<$t>,
                ) -> Result<ricemath_quad::Integral<$t>, Error<$t>> {
                    let mut w = Workspace::<$t, 50>::new();
                    match i {
                        0 => qag(integrand, a, b, Pair::Gk21, o, &mut w),
                        1 => qags(integrand, a, b, o, &mut w),
                        2 => qagi(integrand, a, b, o, &mut w),
                        3 => tanh_sinh(integrand, a, b, o),
                        4 => exp_sinh(integrand, a, b, o),
                        5 => sinh_sinh(integrand, o),
                        6 => romberg(integrand, a, b, o),
                        _ => adaptive_simpson(integrand, a, b, o),
                    }
                }
                fn assert_same(out: RmQuadIntegral<$t>, e: ricemath_quad::Integral<$t>) {
                    let e = RmQuadIntegral::from(e);
                    assert_eq!(out.value.to_bits(), e.value.to_bits());
                    assert_eq!(out.abserr.to_bits(), e.abserr.to_bits());
                    assert_eq!(
                        (out.evaluations, out.steps, out.status),
                        (e.evaluations, e.steps, e.status)
                    );
                }
                unsafe fn dispatch(
                    i: usize,
                    f: RmQuadFn<$t>,
                    ctx: *mut c_void,
                    a: $t,
                    b: $t,
                    o: *const RmQuadOptions<$t>,
                    out: *mut RmQuadIntegral<$t>,
                    d: *mut RmQuadErrorDetail,
                ) -> i32 {
                    // SAFETY: caller ensures valid or intentionally null pointers and non-unwinding callbacks.
                    unsafe {
                        match i {
                            0 => $qag(f, ctx, a, b, 2, 50, o, out, d),
                            1 => $qags(f, ctx, a, b, 50, o, out, d),
                            2 => $qagi(f, ctx, a, b, 50, o, out, d),
                            3 => $tanh(f, ctx, a, b, o, out, d),
                            4 => $exp(f, ctx, a, b, o, out, d),
                            5 => $sinh(f, ctx, o, out, d),
                            6 => $romberg(f, ctx, a, b, o, out, d),
                            _ => $simpson(f, ctx, a, b, o, out, d),
                        }
                    }
                }
                fn check_routines(
                    defaults: &Options<$t>,
                    o: &mut RmQuadOptions<$t>,
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                ) {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    for (i, a, b) in [
                        (0, 0.0, 1.0),
                        (1, 0.0, 1.0),
                        (2, 0.0, <$t>::INFINITY),
                        (2, <$t>::NEG_INFINITY, <$t>::INFINITY),
                        (3, 0.0, 1.0),
                        (4, 0.0, <$t>::INFINITY),
                        (5, 0.0, 0.0),
                        (6, 0.0, 1.0),
                        (7, 0.0, 1.0),
                    ] {
                        count = 0;
                        // SAFETY: pointers are live and disjoint; callback never unwinds.
                        unsafe {
                            assert_eq!(dispatch(i, Some(lorentz), ctx, a, b, o, out, d), 0);
                            assert_same(*out, core_call(i, a, b, defaults).unwrap());
                            assert_eq!(count, out.evaluations);
                            assert_eq!(d.code, 0);
                            assert_unused_detail_numbers(d);
                            assert_eq!(d.reason, [0; 128]);
                            let saved = *out;
                            count = 0;
                            let opt_code = match i {
                                0 => 1797,
                                1 | 2 => 1541,
                                5 => 773,
                                _ => 1285,
                            };
                            let out_code = match i {
                                0 => 2053,
                                1 | 2 => 1797,
                                5 => 1029,
                                _ => 1541,
                            };
                            for (f, op, dest, code) in [
                                (None, core::ptr::from_ref(o), core::ptr::from_mut(out), 261),
                                (
                                    RmQuadFn::<$t>::Some(lorentz),
                                    core::ptr::null(),
                                    core::ptr::from_mut(out),
                                    opt_code,
                                ),
                                (Some(lorentz), core::ptr::from_ref(o), null_mut(), out_code),
                            ] {
                                assert_eq!(dispatch(i, f, ctx, a, b, op, dest, d), code);
                                assert_eq!(d.code, code);
                                assert_unused_detail_numbers(d);
                                assert_detail_text(d.reason, "the pointer is null");
                            }
                            o.max_evaluations = 0;
                            assert_eq!(dispatch(i, Some(lorentz), ctx, a, b, o, out, d), 3);
                            let mut invalid = *defaults;
                            invalid.max_evaluations = 0;
                            let err = core_call(i, a, b, &invalid).unwrap_err();
                            assert_reason!(d, err);
                            o.max_evaluations = defaults.max_evaluations;
                            assert_eq!(*out, saved);
                            assert_eq!(count, 0);
                        }
                    }
                }
                fn check_limits(
                    defaults: &Options<$t>,
                    o: &RmQuadOptions<$t>,
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                ) {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    for limit in [200, 1000] {
                        count = 0;
                        // SAFETY: live disjoint pointers and non-unwinding callback.
                        let code = unsafe { $qags(Some(lorentz), ctx, 0.0, 1.0, limit, o, out, d) };
                        assert_eq!(code, 0);
                        let e = if limit == 200 {
                            qags(
                                integrand,
                                0.0,
                                1.0,
                                defaults,
                                &mut Workspace::<$t, 200>::new(),
                            )
                        } else {
                            qags(
                                integrand,
                                0.0,
                                1.0,
                                defaults,
                                &mut Workspace::<$t, 1000>::new(),
                            )
                        }
                        .unwrap();
                        assert_same(*out, e);
                        assert_eq!(count, out.evaluations);
                    }
                }
                fn check_validation(
                    defaults: &Options<$t>,
                    o: &RmQuadOptions<$t>,
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                ) {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    let saved = *out;
                    // SAFETY: live disjoint outputs or null pointers for boundary checks.
                    unsafe {
                        assert_eq!($qags(Some(lorentz), ctx, 0.0, 1.0, 51, o, out, d), 1283);
                        assert_eq!(d.reason, detail_text("limit must be 50, 200 or 1000"));
                        assert_eq!($qag(Some(lorentz), ctx, 0.0, 1.0, 0, 51, o, out, d), 1283);
                        assert_eq!(d.reason, detail_text("pair must be 1 to 6"));
                        assert_eq!(
                            $qag(
                                Some(lorentz),
                                ctx,
                                0.0,
                                1.0,
                                0,
                                51,
                                core::ptr::null(),
                                out,
                                d
                            ),
                            1797
                        );
                        assert_eq!($qag(Some(lorentz), ctx, 0.0, 1.0, 2, 51, o, out, d), 1539);
                        assert_eq!(d.code, 1539);
                        assert_eq!(
                            $qagi(Some(lorentz), ctx, 0.0, <$t>::INFINITY, 51, o, out, d),
                            1283
                        );
                        assert_eq!(d.code, 1283);
                        assert_eq!(
                            $qagi(Some(nan), null_mut(), 0.0, <$t>::INFINITY, 50, o, out, d),
                            258
                        );
                        assert_eq!(d.code, 258);
                        assert_eq!(
                            $qag(None, ctx, 0.0, 1.0, 0, 51, core::ptr::null(), null_mut(), d),
                            261
                        );
                        assert_eq!(d.code, 261);
                        for (i, a, b) in [(3, 0.0, <$t>::INFINITY), (2, 0.0, 1.0)] {
                            assert_eq!(dispatch(i, Some(lorentz), ctx, a, b, o, out, d), 3);
                            let err = core_call(i, a, b, defaults).unwrap_err();
                            assert_reason!(d, err);
                        }
                    }
                    assert_eq!(count, 0);
                    assert_eq!(*out, saved);
                }
                fn check_nonfinite_and_budget(
                    defaults: &Options<$t>,
                    o: &mut RmQuadOptions<$t>,
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                ) {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    let saved = *out;
                    // SAFETY: live disjoint outputs and non-unwinding callbacks.
                    unsafe {
                        assert_eq!($qags(Some(nan), null_mut(), 0.0, 1.0, 50, o, out, d), 258);
                        let err = qags(
                            |_: $t| <$t>::NAN,
                            0.0,
                            1.0,
                            defaults,
                            &mut Workspace::<$t, 50>::new(),
                        )
                        .unwrap_err();
                        let Error::NonFiniteValue { x, .. } = err else {
                            panic!()
                        };
                        assert_eq!(d.expected_value.to_bits(), x.to_f64().to_bits());
                        assert_eq!(d.code, 258);
                        assert!(d.found_value.is_nan());
                        assert_eq!(d.reason, [0; 128]);
                        assert_eq!(*out, saved);
                        o.max_evaluations = 1;
                        let mut limited = *defaults;
                        limited.max_evaluations = 1;
                        let e = qag(
                            integrand,
                            0.0,
                            1.0,
                            Pair::Gk15,
                            &limited,
                            &mut Workspace::<$t, 50>::new(),
                        )
                        .unwrap();
                        assert_ne!(e.status, Status::Converged);
                        count = 0;
                        assert_eq!(
                            $qag(Some(lorentz), ctx, 0.0, 1.0, 1, 50, o, out, null_mut()),
                            0
                        );
                        assert_same(*out, e);
                        assert_eq!(count, out.evaluations);
                    }
                }
                pub(super) fn run() {
                    let defaults = Options::<$t>::default();
                    let mut o = RmQuadOptions {
                        epsabs: defaults.epsabs,
                        epsrel: defaults.epsrel,
                        max_evaluations: defaults.max_evaluations,
                    };
                    let mut out = RmQuadIntegral::<$t>::default();
                    let mut d = dirty_detail();
                    check_routines(&defaults, &mut o, &mut out, &mut d);
                    check_limits(&defaults, &o, &mut out, &mut d);
                    check_validation(&defaults, &o, &mut out, &mut d);
                    check_nonfinite_and_budget(&defaults, &mut o, &mut out, &mut d);
                }
            }
            #[test]
            fn $name() {
                $name::run();
            }
        };
    }
    adaptive_tests!(
        adaptive_f64,
        f64,
        rm_quad_qag,
        rm_quad_qags,
        rm_quad_qagi,
        rm_quad_tanh_sinh,
        rm_quad_exp_sinh,
        rm_quad_sinh_sinh,
        rm_quad_romberg,
        rm_quad_adaptive_simpson
    );
    adaptive_tests!(
        adaptive_f32,
        f32,
        rm_quad_qag_f32,
        rm_quad_qags_f32,
        rm_quad_qagi_f32,
        rm_quad_tanh_sinh_f32,
        rm_quad_exp_sinh_f32,
        rm_quad_sinh_sinh_f32,
        rm_quad_romberg_f32,
        rm_quad_adaptive_simpson_f32
    );
    macro_rules! qagp_tests {
        ($name:ident, $t:ty, $qagp:ident) => {
            mod $name {
                use super::*;
                use ricemath_quad::{
                    Workspace,
                    qags::{qagp, qags},
                };
                unsafe extern "C" fn lorentz(x: $t, ctx: *mut c_void) -> $t {
                    // SAFETY: context points to the live exclusive test counter.
                    unsafe {
                        *ctx.cast::<u32>() += 1;
                    }
                    1.0 / (1.0 + x * x)
                }
                unsafe extern "C" fn nan(_: $t, _: *mut c_void) -> $t {
                    <$t>::NAN
                }
                fn integrand(x: $t) -> $t {
                    1.0 / (1.0 + x * x)
                }
                fn check_success(
                    defaults: &Options<$t>,
                    o: &RmQuadOptions<$t>,
                    points: &[$t; 2],
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                ) -> u32 {
                    let mut count = 0_u32;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    for empty in [false, true] {
                        count = 0;
                        let (p, n) = if empty {
                            (core::ptr::null(), 0)
                        } else {
                            (points.as_ptr(), 2)
                        };
                        let code =
                            // SAFETY: tests supply live disjoint objects or null pointers checked by the ABI.
                            unsafe { $qagp(Some(lorentz), ctx, 0.0, 1.0, p, n, 50, o, out, d) };
                        assert_eq!(code, 0);
                        let mut w = Workspace::<$t, 50>::new();
                        let e = if empty {
                            qags(integrand, 0.0, 1.0, defaults, &mut w)
                        } else {
                            qagp(integrand, 0.0, 1.0, points, defaults, &mut w)
                        }
                        .unwrap();
                        assert_eq!(out.value.to_bits(), e.value.to_bits());
                        assert_eq!(out.abserr.to_bits(), e.abserr.to_bits());
                        let e = RmQuadIntegral::from(e);
                        assert_eq!(
                            (out.evaluations, out.steps, out.status),
                            (e.evaluations, e.steps, e.status)
                        );
                        assert_eq!(count, out.evaluations);
                        assert_eq!(d.code, 0);
                        assert_unused_detail_numbers(d);
                        assert_eq!(d.reason, [0; 128]);
                    }
                    count
                }
                fn check_null_errors(
                    o: &RmQuadOptions<$t>,
                    points: &[$t; 2],
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                    calls: u32,
                ) {
                    let mut count = calls;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    let saved = *out;
                    for detail in [core::ptr::from_mut(d), null_mut()] {
                        for (f, p, n, options, output, code) in [
                            (
                                RmQuadFn::<$t>::Some(lorentz),
                                core::ptr::null(),
                                1,
                                core::ptr::from_ref(o),
                                core::ptr::from_mut(out),
                                1285,
                            ),
                            (None, points.as_ptr(), 2, o, out, 261),
                            (
                                Some(lorentz),
                                points.as_ptr(),
                                2,
                                core::ptr::null(),
                                out,
                                2053,
                            ),
                            (Some(lorentz), points.as_ptr(), 2, o, null_mut(), 2309),
                        ] {
                            // SAFETY: tests supply live disjoint objects or null pointers checked by the ABI.
                            let got = unsafe {
                                $qagp(f, ctx, 0.0, 1.0, p, n, 50, options, output, detail)
                            };
                            assert_eq!(got, code);
                            assert_eq!(*out, saved);
                            assert_eq!(count, calls);
                            if !detail.is_null() {
                                assert_eq!(d.code, code);
                            }
                        }
                    }
                }
                fn check_value_errors(
                    defaults: &Options<$t>,
                    o: &RmQuadOptions<$t>,
                    points: &[$t; 2],
                    out: &mut RmQuadIntegral<$t>,
                    d: &mut RmQuadErrorDetail,
                    calls: u32,
                ) {
                    let mut count = calls;
                    let ctx = core::ptr::from_mut(&mut count).cast();
                    let saved = *out;
                    let bad = [0.75, 0.25];
                    for detail in [core::ptr::from_mut(d), null_mut()] {
                        // SAFETY: tests supply live disjoint objects; invalid points are rejected.
                        let got = unsafe {
                            $qagp(
                                Some(lorentz),
                                ctx,
                                0.0,
                                1.0,
                                bad.as_ptr(),
                                2,
                                50,
                                o,
                                out,
                                detail,
                            )
                        };
                        assert_eq!(got, 3);
                        if !detail.is_null() {
                            assert_eq!(d.reason, detail_text("points"));
                        }
                        // SAFETY: tests supply live disjoint objects; invalid limit is rejected.
                        let got = unsafe {
                            $qagp(
                                Some(lorentz),
                                ctx,
                                0.0,
                                1.0,
                                points.as_ptr(),
                                2,
                                51,
                                o,
                                out,
                                detail,
                            )
                        };
                        assert_eq!(got, 1795);
                        if !detail.is_null() {
                            assert_eq!(d.reason, detail_text("limit must be 50, 200 or 1000"));
                        }
                        // SAFETY: tests supply live disjoint objects; nan callback never unwinds.
                        let got = unsafe {
                            $qagp(
                                Some(nan),
                                ctx,
                                0.0,
                                1.0,
                                points.as_ptr(),
                                2,
                                50,
                                o,
                                out,
                                detail,
                            )
                        };
                        assert_eq!(got, 258);
                        if !detail.is_null() {
                            let err = qagp(
                                |_: $t| <$t>::NAN,
                                0.0,
                                1.0,
                                points,
                                defaults,
                                &mut Workspace::<$t, 50>::new(),
                            )
                            .unwrap_err();
                            let Error::NonFiniteValue { x, .. } = err else {
                                panic!()
                            };
                            assert_eq!(d.expected_value.to_bits(), x.to_f64().to_bits());
                            assert_eq!(d.code, 258);
                            assert!(d.found_value.is_nan());
                        }
                        assert_eq!(*out, saved);
                        assert_eq!(count, calls);
                    }
                }
                pub(super) fn run() {
                    let defaults = Options::<$t>::default();
                    let o = RmQuadOptions {
                        epsabs: defaults.epsabs,
                        epsrel: defaults.epsrel,
                        max_evaluations: defaults.max_evaluations,
                    };
                    let points = [0.25, 0.5];
                    let mut out = RmQuadIntegral::<$t>::default();
                    let mut d = dirty_detail();
                    let calls = check_success(&defaults, &o, &points, &mut out, &mut d);
                    check_null_errors(&o, &points, &mut out, &mut d, calls);
                    check_value_errors(&defaults, &o, &points, &mut out, &mut d, calls);
                }
            }
            #[test]
            fn $name() {
                $name::run();
            }
        };
    }
    qagp_tests!(qagp_f64, f64, rm_quad_qagp);
    qagp_tests!(qagp_f32, f32, rm_quad_qagp_f32);
    macro_rules! array_tests {
        ($name:ident, $t:ty, $trap:ident, $trap_x:ident, $simp:ident, $eps:ident) => {
            mod $name {
                use super::*;
                use ricemath_quad::{extrapolation::EpsilonTable, sampled};
                fn check_sampled(d: &mut RmQuadErrorDetail) {
                    let y: [$t; 5] = [1.0, 4.0, 9.0, 16.0, 25.0];
                    let x: [$t; 5] = [0.0, 0.5, 2.0, 3.0, 5.0];
                    let mut out: $t = -9.0;
                    // SAFETY: arrays are readable and outputs live, aligned and disjoint;
                    // null pointers are supplied only to exercise boundary validation.
                    unsafe {
                        let call = |i, x, y, n, out, d| match i {
                            0 => $trap(y, n, 0.5, out, d),
                            1 => $simp(y, n, 0.5, out, d),
                            _ => $trap_x(x, y, n, out, d),
                        };
                        let core = |i, x: &[$t], y: &[$t]| match i {
                            0 => sampled::trapezoid(y, 0.5),
                            1 => sampled::simpson(y, 0.5),
                            _ => sampled::trapezoid_x(x, y),
                        };
                        for i in 0..3 {
                            for n in [4, 5] {
                                assert_eq!(call(i, x.as_ptr(), y.as_ptr(), n, &mut out, d), 0);
                                assert_eq!(
                                    out.to_bits(),
                                    core(i, &x[..n], &y[..n]).unwrap().to_bits()
                                );
                                assert_eq!(d.code, 0);
                                assert_unused_detail_numbers(d);
                                assert_eq!(d.reason, [0; 128]);
                            }
                            let saved = out.to_bits();
                            assert_eq!(
                                call(i, core::ptr::null(), core::ptr::null(), 0, &mut out, d),
                                3
                            );
                            let err = core(i, &[], &[]).unwrap_err();
                            assert_reason!(d, err);
                            assert_eq!(out.to_bits(), saved);
                            let null_y = if i == 2 { 517 } else { 261 };
                            assert_eq!(
                                call(i, x.as_ptr(), core::ptr::null(), 3, &mut out, d),
                                null_y
                            );
                            assert_eq!(d.code, null_y);
                            assert_eq!(out.to_bits(), saved);
                            assert_eq!(call(i, x.as_ptr(), y.as_ptr(), 3, null_mut(), d), 1029);
                            assert_eq!(d.code, 1029);
                            if i == 2 {
                                assert_eq!(
                                    call(i, core::ptr::null(), y.as_ptr(), 3, &mut out, d),
                                    261
                                );
                                assert_eq!(out.to_bits(), saved);
                            }
                            let bad = [1.0, <$t>::NAN, 3.0];
                            assert_eq!(call(i, x.as_ptr(), bad.as_ptr(), 3, &mut out, d), 3);
                            let err = core(i, &x[..3], &bad).unwrap_err();
                            assert_reason!(d, err);
                            assert_eq!(out.to_bits(), saved);
                            assert_eq!(call(i, x.as_ptr(), y.as_ptr(), 5, &mut out, null_mut()), 0);
                        }
                    }
                }
                fn check_epsilon(d: &mut RmQuadErrorDetail) {
                    let mut terms = [<$t>::from(0_u8); 10];
                    let mut sum: $t = 0.0;
                    for (i, term) in terms.iter_mut().enumerate() {
                        sum += (if i % 2 == 0 { 1.0 } else { -1.0 })
                            / <$t>::from(u8::try_from(i + 1).unwrap());
                        *term = sum;
                    }
                    let mut result = RmQuadExtrapolation::<$t>::default();
                    // SAFETY: arrays are readable and outputs live, aligned and disjoint;
                    // null pointers are supplied only to exercise boundary validation.
                    unsafe {
                        for n in [1, 2, 10] {
                            let mut table = EpsilonTable::<$t>::new();
                            let mut expected = table.push(terms[0]);
                            for &term in &terms[1..n] {
                                expected = table.push(term);
                            }
                            assert_eq!($eps(terms.as_ptr(), n, &mut result, d), 0);
                            assert_eq!(result.value.to_bits(), expected.value.to_bits());
                            assert_eq!(result.abserr.to_bits(), expected.abserr.to_bits());
                            assert_eq!(d.code, 0);
                            assert_unused_detail_numbers(d);
                            assert_eq!(d.reason, [0; 128]);
                        }
                        let saved = result;
                        assert_eq!($eps(core::ptr::null(), 0, &mut result, d), 515);
                        assert_eq!(d.code, 515);
                        assert_eq!(d.reason, detail_text("at least one term is required"));
                        assert_eq!(result, saved);
                        assert_eq!($eps(core::ptr::null(), 3, &mut result, d), 261);
                        assert_eq!(d.code, 261);
                        assert_eq!(result, saved);
                        assert_eq!($eps(terms.as_ptr(), 3, null_mut(), d), 773);
                        assert_eq!(d.code, 773);
                        assert_eq!($eps(terms.as_ptr(), 10, &mut result, null_mut()), 0);
                        assert_eq!(result, saved);
                    }
                }
                pub(super) fn run() {
                    let mut d = dirty_detail();
                    check_sampled(&mut d);
                    check_epsilon(&mut d);
                }
            }
            #[test]
            fn $name() {
                $name::run();
            }
        };
    }
    array_tests!(
        arrays_f64,
        f64,
        rm_quad_trapezoid,
        rm_quad_trapezoid_x,
        rm_quad_simpson,
        rm_quad_epsilon_limit
    );
    array_tests!(
        arrays_f32,
        f32,
        rm_quad_trapezoid_f32,
        rm_quad_trapezoid_x_f32,
        rm_quad_simpson_f32,
        rm_quad_epsilon_limit_f32
    );
    #[test]
    fn rule_lists() {
        let orders = ricemath_quad::GAUSS_LEGENDRE_ORDERS;
        assert_eq!(
            rm_quad_gauss_legendre_order_count(),
            u32::try_from(orders.len()).unwrap()
        );
        for (i, &order) in orders.iter().enumerate() {
            assert_eq!(
                rm_quad_gauss_legendre_order(u32::try_from(i).unwrap()),
                order
            );
        }
        for index in [u32::try_from(orders.len()).unwrap(), u32::MAX] {
            assert_eq!(rm_quad_gauss_legendre_order(index), 0);
        }
        for pair in Pair::ALL {
            assert_eq!(rm_quad_pair_points(pair.key()), pair.kronrod_points());
        }
        for pair in [0, 7, u32::MAX] {
            assert_eq!(rm_quad_pair_points(pair), 0);
        }
    }
    fn assert_error_kinds() {
        for (kind, text) in [
            (0, c"ok"),
            (1, c"unknown"),
            (2, c"non_finite_value"),
            (3, c"invalid_input"),
            (4, c"unknown"),
            (5, c"null_pointer"),
            (6, c"panic"),
            (7, c"unknown_error"),
            (99, c"unknown"),
        ] {
            for code in [kind, kind + 256] {
                assert_eq!(rm_quad_error_kind(code), kind);
                assert_eq!(
                    // SAFETY: names have static storage and are NUL-terminated.
                    unsafe { CStr::from_ptr(rm_quad_error_kind_name(code)) },
                    text
                );
            }
        }
    }
    #[test]
    fn names_version_and_reason() {
        for (code, text) in [
            (0, "ok"),
            (2, "non_finite_value"),
            (3, "invalid_input"),
            (5, "null_pointer"),
            (6, "panic"),
            (7, "unknown_error"),
            (1, "unknown"),
            (4, "unknown"),
            (99, "unknown"),
        ] {
            // SAFETY: exports return static NUL-terminated text.
            let name = unsafe { CStr::from_ptr(rm_quad_code_name(code)) };
            assert_eq!(name.to_str().unwrap(), text);
        }
        assert_eq!(error_code(3, "missing", &["f", "out"]), 3);
        assert_eq!(error_code(3, "out", &["f", "out"]), 515);
        assert_eq!(rm_quad_error_kind(1283), 3);
        assert_error_kinds();
        for (code, text) in [
            (0, "converged"),
            (1, "subdivision_limit"),
            (2, "roundoff"),
            (3, "bad_integrand"),
            (4, "no_convergence"),
            (5, "divergent"),
            (6, "evaluation_limit"),
            (7, "unknown"),
            (-1, "unknown"),
        ] {
            // SAFETY: exports return static NUL-terminated text.
            let name = unsafe { CStr::from_ptr(rm_quad_status_name(code)) };
            assert_eq!(name.to_str().unwrap(), text);
        }
    }
    #[test]
    fn version_reason_and_pairs() {
        // SAFETY: version is static and NUL-terminated.
        let version = unsafe { CStr::from_ptr(rm_quad_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_quad::VERSION);
        let bytes = detail_text::<128>(&"a".repeat(200));
        assert_eq!(&bytes[..127], &[c_char::from_ne_bytes(*b"a"); 127]);
        assert_eq!(bytes[127], 0);
        for (i, p) in Pair::ALL.into_iter().enumerate() {
            assert_eq!(pair_of(u32::try_from(i).unwrap() + 1), Some(p));
        }
    }
}
