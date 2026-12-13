//! Safe typed dispatch to scalar, AVX2 or NEON lane operations.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
// Keep override selection separate from probing so it can be checked without
// changing the process environment or starting a second executable.
#[cfg(feature = "std")]
fn select_simd(requested: Option<&str>, available: impl FnOnce() -> bool) -> bool {
    requested != Some("scalar") && available()
}

fn available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        cfg!(any(
            all(target_arch = "x86_64", target_feature = "avx2"),
            all(target_arch = "aarch64", target_feature = "neon")
        ))
    }
}

fn enabled() -> bool {
    #[cfg(feature = "std")]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            let requested = std::env::var("RICEMATH_QUAD_BATCH_KERNEL");
            select_simd(requested.as_deref().ok(), available)
        })
    }
    #[cfg(not(feature = "std"))]
    {
        available()
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if enabled() {
        if cfg!(target_arch = "aarch64") {
            "aarch64 neon"
        } else {
            "x86-64-v3 avx2"
        }
    } else {
        "scalar"
    }
}
macro_rules! wrapper {
    ($t:ident, $name:ident, $($arg:ident: $ty:ty),*) => {
        pub(crate) fn $name($($arg: $ty),*) {
            #[cfg(target_arch = "x86_64")]
            if super::enabled() {
                // SAFETY: dispatch verifies AVX2 support; the kernel checks slice lengths.
                unsafe { super::x86_64::$t::$name($($arg),*); }
                return;
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if super::enabled() {
                // SAFETY: NEON is enabled at compile time; the kernel checks slice lengths.
                unsafe { super::aarch64::$t::$name($($arg),*); }
                return;
            }
            crate::batch::kernel::$name($($arg),*);
        }
    };
}
macro_rules! dispatch { ($t:ident) => {
    pub(crate) mod $t {
        wrapper!($t, gl_nodes, centr: &[$t], hlgth: &[$t], x: $t, minus: &mut [$t], plus: &mut [$t]);
        wrapper!($t, gl_add_pair, sum: &mut [$t], w: $t, f1: &[$t], f2: &[$t]);
        wrapper!($t, gl_add_centre, sum: &mut [$t], w: $t, fc: &[$t]);
        wrapper!($t, trapezoid_add, value: &mut [$t], dx: &[$t], y0: &[$t], y1: &[$t]);
        wrapper!($t, simpson_add, sum: &mut [$t], y0: &[$t], y1: &[$t], y2: &[$t]);
    }
}; }
dispatch!(f64);
dispatch!(f32);

#[cfg(all(test, feature = "std"))]
mod tests {
    #[test]
    fn runtime_dispatch_reports_the_selected_kernel() {
        // Given the process override and CPU capabilities, the cached selection agrees.
        let requested = std::env::var("RICEMATH_QUAD_BATCH_KERNEL");
        let supported = super::available();
        let expected = requested.as_deref() != Ok("scalar") && supported;
        assert_eq!(super::enabled(), expected);
        let name = if expected {
            if cfg!(target_arch = "aarch64") {
                "aarch64 neon"
            } else {
                "x86-64-v3 avx2"
            }
        } else {
            "scalar"
        };
        assert_eq!(super::kernel_name(), name);
        #[cfg(target_arch = "x86_64")]
        {
            if supported {
                assert!(std::is_x86_feature_detected!("avx2"));
                assert!(std::is_x86_feature_detected!("fma"));
            } else {
                assert!(
                    !std::is_x86_feature_detected!("avx2") || !std::is_x86_feature_detected!("fma")
                );
            }
        }
    }

    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    #[test]
    fn dispatch_checks_cpus_missing_one_required_feature() {
        // Given an emulated CPU missing either capability, selection must remain scalar.
        for cpu in ["max,-avx2", "max,-fma"] {
            let status = std::process::Command::new("qemu-x86_64")
                .args(["-cpu", cpu])
                .arg(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "simd::tests::runtime_dispatch_reports_the_selected_kernel",
                ])
                .env("RICEMATH_QUAD_BATCH_KERNEL", "auto")
                .status();
            match status {
                Ok(status) => assert!(status.success(), "CPU {cpu}: {status}"),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
                Err(error) => panic!("cannot start CPU probe: {error}"),
            }
        }
    }

    #[test]
    fn scalar_override_skips_simd_detection() {
        // Given a scalar override, selection must not depend on the CPU probe.
        let probed = core::cell::Cell::new(false);
        assert!(!super::select_simd(Some("scalar"), || {
            probed.set(true);
            true
        }));
        assert!(!probed.get());
    }

    #[test]
    fn other_overrides_preserve_cpu_detection() {
        for requested in [None, Some(""), Some("auto"), Some("SCALAR")] {
            for available in [false, true] {
                assert_eq!(super::select_simd(requested, || available), available);
            }
        }
        assert!(!super::select_simd(Some("scalar"), || false));
    }
}
