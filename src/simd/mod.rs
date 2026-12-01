//! Safe typed dispatch to scalar or AVX2 lane operations.
#[cfg(target_arch = "x86_64")]
mod x86_64;
fn enabled() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            std::env::var("RICEMATH_QUAD_BATCH_KERNEL").as_deref() != Ok("scalar")
                && std::is_x86_feature_detected!("avx2")
                && std::is_x86_feature_detected!("fma")
        })
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        cfg!(all(target_arch = "x86_64", target_feature = "avx2"))
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if enabled() {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    }
}
macro_rules! dispatch {
    ($t:ident) => {
        pub(crate) mod $t {
            pub(crate) fn gl_nodes(
                centr: &[$t],
                hlgth: &[$t],
                x: $t,
                minus: &mut [$t],
                plus: &mut [$t],
            ) {
                #[cfg(target_arch = "x86_64")]
                if super::enabled() {
                    // SAFETY: dispatch verifies AVX2 support; slices are checked by the kernel.
                    unsafe {
                        super::x86_64::$t::gl_nodes(centr, hlgth, x, minus, plus);
                    }
                    return;
                }
                crate::batch::kernel::gl_nodes(centr, hlgth, x, minus, plus);
            }
            pub(crate) fn gl_add_pair(sum: &mut [$t], w: $t, f1: &[$t], f2: &[$t]) {
                #[cfg(target_arch = "x86_64")]
                if super::enabled() {
                    // SAFETY: dispatch verifies AVX2 support; slices are checked by the kernel.
                    unsafe {
                        super::x86_64::$t::gl_add_pair(sum, w, f1, f2);
                    }
                    return;
                }
                crate::batch::kernel::gl_add_pair(sum, w, f1, f2);
            }
            pub(crate) fn gl_add_centre(sum: &mut [$t], w: $t, fc: &[$t]) {
                #[cfg(target_arch = "x86_64")]
                if super::enabled() {
                    // SAFETY: dispatch verifies AVX2 support; slices are checked by the kernel.
                    unsafe {
                        super::x86_64::$t::gl_add_centre(sum, w, fc);
                    }
                    return;
                }
                crate::batch::kernel::gl_add_centre(sum, w, fc);
            }
            pub(crate) fn trapezoid_add(value: &mut [$t], dx: &[$t], y0: &[$t], y1: &[$t]) {
                #[cfg(target_arch = "x86_64")]
                if super::enabled() {
                    // SAFETY: dispatch verifies AVX2 support; slices are checked by the kernel.
                    unsafe {
                        super::x86_64::$t::trapezoid_add(value, dx, y0, y1);
                    }
                    return;
                }
                crate::batch::kernel::trapezoid_add(value, dx, y0, y1);
            }
            pub(crate) fn simpson_add(sum: &mut [$t], y0: &[$t], y1: &[$t], y2: &[$t]) {
                #[cfg(target_arch = "x86_64")]
                if super::enabled() {
                    // SAFETY: dispatch verifies AVX2 support; slices are checked by the kernel.
                    unsafe {
                        super::x86_64::$t::simpson_add(sum, y0, y1, y2);
                    }
                    return;
                }
                crate::batch::kernel::simpson_add(sum, y0, y1, y2);
            }
        }
    };
}
dispatch!(f64);
dispatch!(f32);
