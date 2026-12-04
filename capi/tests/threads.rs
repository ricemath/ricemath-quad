#![expect(
    clippy::borrow_as_ptr,
    clippy::cast_sign_loss,
    clippy::multiple_unsafe_ops_per_block,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Concurrent C boundary calls reproduce every sequential output field.
#[path = "../../tests/common/mod.rs"]
#[expect(
    clippy::elidable_lifetime_names,
    clippy::expect_used,
    clippy::float_cmp,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::catalog::{PROBLEMS, Problem};
use core::ffi::c_void;
use ricemath_quad_capi::{
    RmQuadErrorDetail, RmQuadIntegral, RmQuadOptions, RmQuadRule, fault_at, rm_quad_gauss_kronrod,
    rm_quad_qags, rm_quad_tanh_sinh,
};

unsafe extern "C" fn callback(x: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: measure passes a live, immutable Problem for the duration of each call.
    unsafe { (&*ctx.cast::<Problem>()).f(x) }
}

// Compare floating fields as bits, including NaNs and signed zero; ignore padding.
fn integral_bits(out: RmQuadIntegral<f64>) -> [u64; 5] {
    [
        out.value.to_bits(),
        out.abserr.to_bits(),
        out.evaluations.into(),
        out.steps.into(),
        out.status as u64,
    ]
}

#[derive(Debug, PartialEq)]
struct DetailBits {
    code: i32,
    set: u32,
    integers: [u64; 3],
    values: [u64; 2],
    field: [core::ffi::c_char; 32],
    reason: [core::ffi::c_char; 128],
}
impl From<RmQuadErrorDetail> for DetailBits {
    fn from(d: RmQuadErrorDetail) -> Self {
        Self {
            code: d.code,
            set: d.set,
            integers: [d.expected, d.found, d.index],
            values: [d.expected_value.to_bits(), d.found_value.to_bits()],
            field: d.field,
            reason: d.reason,
        }
    }
}

fn measure(problem: &Problem) -> [(i32, [u64; 5], DetailBits); 3] {
    let ctx = core::ptr::from_ref(problem).cast_mut().cast();
    let mut options = RmQuadOptions {
        epsabs: 1e-12,
        epsrel: 1e-10,
        max_evaluations: 2079,
    };
    // Markers make error returns comparable as well: out must remain unchanged.
    let mut qags = RmQuadIntegral::default();
    let mut tanh = RmQuadIntegral::default();
    let mut rule = RmQuadRule::default();
    let mut qags_detail = fault_at(0, "", "", &[]).detail();
    let mut tanh_detail = qags_detail;
    let mut rule_detail = qags_detail;
    // SAFETY: callback reads problem; live inputs and writable outputs are disjoint.
    let qags_code = unsafe {
        rm_quad_qags(
            Some(callback),
            ctx,
            problem.a,
            problem.b,
            50,
            &options,
            &mut qags,
            &mut qags_detail,
        )
    };
    options.max_evaluations = 4096;
    // SAFETY: callback reads problem; live inputs and writable outputs are disjoint.
    let tanh_code = unsafe {
        rm_quad_tanh_sinh(
            Some(callback),
            ctx,
            problem.a,
            problem.b,
            &options,
            &mut tanh,
            &mut tanh_detail,
        )
    };
    // SAFETY: callback reads problem; live inputs and writable outputs are disjoint.
    let rule_code = unsafe {
        rm_quad_gauss_kronrod(
            Some(callback),
            ctx,
            problem.a,
            problem.b,
            2,
            &mut rule,
            &mut rule_detail,
        )
    };
    [
        (qags_code, integral_bits(qags), qags_detail.into()),
        (tanh_code, integral_bits(tanh), tanh_detail.into()),
        (
            rule_code,
            [
                rule.result.to_bits(),
                rule.abserr.to_bits(),
                rule.resabs.to_bits(),
                rule.resasc.to_bits(),
                rule.evaluations.into(),
            ],
            rule_detail.into(),
        ),
    ]
}

#[test]
fn concurrent_calls_match_sequential_bits() {
    let problems: Vec<_> = PROBLEMS
        .iter()
        .filter(|p| p.a.is_finite() && p.b.is_finite())
        .collect();
    assert_eq!(problems.len(), 58);
    let baseline: Vec<_> = problems.iter().map(|p| measure(p)).collect();
    let barrier = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        for start in 0..4 {
            let (problems, baseline, barrier) = (&problems, &baseline, &barrier);
            scope.spawn(move || {
                barrier.wait();
                for repeat in 0..5 {
                    for offset in 0..problems.len() {
                        let i = (start + offset) % problems.len();
                        assert_eq!(
                            measure(problems[i]),
                            baseline[i],
                            "{}: thread {start}, repeat {repeat}",
                            problems[i].id
                        );
                    }
                }
            });
        }
    });
}

#[test]
fn error_code_decodes_after_thread_exit_and_another_failure() {
    let code = std::thread::spawn(|| {
        let options = RmQuadOptions::<f64>::default();
        let mut out = RmQuadIntegral::default();
        // SAFETY: invalid limit prevents callback use; inputs and output are live and disjoint.
        unsafe {
            rm_quad_qags(
                Some(callback),
                core::ptr::null_mut(),
                0.0,
                1.0,
                51,
                &options,
                &mut out,
                core::ptr::null_mut(),
            )
        }
    })
    .join()
    .unwrap();
    assert_eq!(code, 1283);
    std::thread::spawn(move || {
        use ricemath_quad_capi::{
            rm_quad_error_kind, rm_quad_error_kind_name, rm_quad_trapezoid_x,
        };
        let x = [0.0_f64];
        let mut out = 0.0;
        assert_eq!(
            // SAFETY: null y is checked before reading; x and output are live and disjoint.
            unsafe {
                rm_quad_trapezoid_x(
                    x.as_ptr(),
                    core::ptr::null(),
                    1,
                    &mut out,
                    core::ptr::null_mut(),
                )
            },
            517
        );
        assert_eq!(rm_quad_error_kind(code), 3);
        assert_eq!(
            // SAFETY: the name has static storage and is NUL-terminated.
            unsafe { core::ffi::CStr::from_ptr(rm_quad_error_kind_name(code)) },
            c"invalid_input"
        );
        assert_eq!((code >> 8) - 1, 4);
    })
    .join()
    .unwrap();
}
