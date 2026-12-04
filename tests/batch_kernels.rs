//! Bitwise equivalence across dispatch modes, tails, and extreme finite values.
#[rustfmt::skip]
mod cases {
    use ricemath_quad::{batch::*, gauss_legendre, simpson, trapezoid, Error, Float};
    trait Bits: Float { fn bits(self) -> u64; }
    impl Bits for f64 { fn bits(self) -> u64 { self.to_bits() } }
    impl Bits for f32 { fn bits(self) -> u64 { u64::from(self.to_bits()) } }
    fn equal<T: Bits>(a: Result<T, Error<T>>, b: Result<T, Error<T>>) {
        match (a, b) {
            (Ok(x), Ok(y)) => assert_eq!(x.bits(), y.bits()),
            (Err(Error::NonFiniteValue {x, value}), Err(Error::NonFiniteValue {x: y, value: v})) =>
                assert_eq!((x.bits(), value.bits()), (y.bits(), v.bits())),
            (x, y) => assert_eq!(x, y),
        }
    }
    fn exercise<T: Bits>(len: usize, values: &[T]) -> Vec<u64> {
        let mut bits = Vec::new();
        let a: Vec<_> = (0..len).map(|i| values[i % values.len()]).collect();
        let b: Vec<_> = a.iter().rev().copied().collect();
        let mut out = vec![Ok(T::ZERO); len];
        for order in [1, 2, 7, 20, 128] {
            gauss_legendre_batch(|_, xs, vs| {
                for (&x, v) in xs.iter().zip(vs) { *v = x * x + T::ONE; }
            }, &a, &b, order, &mut out).unwrap();
            bits.extend(out.iter().filter_map(|v| v.as_ref().ok().map(|v| v.bits())));
            for i in 0..len { equal(out[i], gauss_legendre(|x| x*x + T::ONE, a[i], b[i], order)); }
        }
        for n in 1..=17 {
            let y: Vec<_> = (0..n*len).map(|i| values[i % values.len()]).collect();
            for which in 0..2 {
                let batch = if which == 0 { trapezoid_batch } else { simpson_batch };
                let scalar = if which == 0 { trapezoid } else { simpson };
                batch(&y, len, &b, &mut out).unwrap();
                bits.extend(out.iter().filter_map(|v| v.as_ref().ok().map(|v| v.bits())));
                for (i, &result) in out.iter().enumerate() {
                    let lane: Vec<_> = y.iter().skip(i).step_by(len).copied().collect();
                    equal(result, scalar(&lane, b[i]));
                }
            }
        }
        bits
    }
    #[test] fn dispatch_matches_scalar_rules() {
        println!("{}", batch_kernel());
        let expected = "scalar";
        #[cfg(all(feature = "simd", target_arch = "x86_64", feature = "std"))]
        let expected = if std::env::var("RICEMATH_QUAD_BATCH_KERNEL").as_deref() != Ok("scalar")
            && std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
            "x86-64-v3 avx2"
        } else { expected };
        #[cfg(all(feature = "simd", target_arch = "aarch64", target_feature = "neon"))]
        let expected = if cfg!(not(feature = "std"))
            || std::env::var("RICEMATH_QUAD_BATCH_KERNEL").as_deref() != Ok("scalar") {
            "aarch64 neon"
        } else { expected };
        assert_eq!(batch_kernel(), expected);
        exercise(65, &[-1.0_f64, 0.25, 2.0]); exercise(65, &[-1.0_f32, 0.25, 2.0]);
    }
    #[cfg(all(feature = "simd", feature = "std"))]
    pub(super) fn snapshot_f64() -> Vec<u64> { exercise(65, &[-1.0_f64, 0.25, 2.0]) }
    #[cfg(all(feature = "simd", feature = "std"))]
    pub(super) fn snapshot_f32() -> Vec<u64> { exercise(65, &[-1.0_f32, 0.25, 2.0]) }
    #[test] fn odd_lane_counts() {
        for len in 1..=17 {
            exercise(len, &[-1.0_f64, 0.25, 2.0]); exercise(len, &[-1.0_f32, 0.25, 2.0]);
        }
    }
    #[test] fn special_values() {
        for len in 1..=17 {
            exercise(len, &[-0.0_f64, f64::from_bits(1), -f64::from_bits(1), f64::MAX, -f64::MAX, 1.0, -1.0]);
            exercise(len, &[-0.0_f32, f32::from_bits(1), -f32::from_bits(1), f32::MAX, -f32::MAX, 1.0, -1.0]);
        }
    }
}

#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn batch_paths_have_equal_bits() {
    if std::env::var_os("RICEMATH_QUAD_COMPARE_CHILD").is_some() {
        println!(
            "batch bits: {:?} {:?}",
            cases::snapshot_f64(),
            cases::snapshot_f32()
        );
        return;
    }
    let run = |scalar| {
        let executable = std::env::current_exe().unwrap();
        #[cfg(target_arch = "aarch64")]
        let mut child =
            if let Ok(runner) = std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER") {
                // Cargo's QEMU runner must also launch the comparison subprocesses.
                let mut args = runner.split_whitespace();
                let mut command = std::process::Command::new(args.next().unwrap());
                command.args(args).arg(&executable);
                command
            } else {
                std::process::Command::new(&executable)
            };
        #[cfg(not(target_arch = "aarch64"))]
        let mut child = std::process::Command::new(executable);
        child
            .args(["--exact", "batch_paths_have_equal_bits", "--nocapture"])
            .env("RICEMATH_QUAD_COMPARE_CHILD", "1");
        if scalar {
            child.env("RICEMATH_QUAD_BATCH_KERNEL", "scalar");
        } else {
            child.env_remove("RICEMATH_QUAD_BATCH_KERNEL");
        }
        let output = child.output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .find(|line| line.starts_with("batch bits: "))
            .unwrap()
            .to_owned()
    };
    assert_eq!(run(false), run(true));
}
