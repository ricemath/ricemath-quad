//! Bitwise scalar equivalence and batch layout contracts.
#[expect(
    clippy::elidable_lifetime_names,
    clippy::float_cmp,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "Shared catalog and fixture readers retain their existing lint baseline"
)]
mod common;
#[rustfmt::skip]
mod cases {
    use super::common;
    use ricemath_quad::{batch::*, gauss_legendre, simpson, trapezoid, Error, Float, GAUSS_LEGENDRE_ORDERS};
    trait Bits: Float { fn bits(self) -> u64; }
    impl Bits for f64 { fn bits(self) -> u64 { self.to_bits() } }
    impl Bits for f32 { fn bits(self) -> u64 { u64::from(self.to_bits()) } }
    fn equal<T: Bits>(a: Result<T, Error<T>>, b: Result<T, Error<T>>) {
        match (a, b) {
            (Ok(x), Ok(y)) => assert_eq!(x.bits(), y.bits()),
            (Err(Error::NonFiniteValue { x, value }), Err(Error::NonFiniteValue { x: y, value: v })) =>
                assert_eq!((x.bits(), value.bits()), (y.bits(), v.bits())),
            (a, b) => assert_eq!(a, b),
        }
    }
    fn catalog<T: Bits>() {
        let ps: Vec<_> = common::catalog::PROBLEMS.iter().filter(|p| p.a.is_finite() && p.b.is_finite()).collect();
        let a: Vec<_> = ps.iter().map(|p| T::from_f64(p.a)).collect();
        let b: Vec<_> = ps.iter().map(|p| T::from_f64(p.b)).collect();
        for &n in GAUSS_LEGENDRE_ORDERS {
            let mut out = vec![Ok(T::ZERO); a.len()];
            gauss_legendre_batch(|first, xs, vs| {
                for (i, (&x, v)) in xs.iter().zip(vs).enumerate() { *v = T::from_f64(ps[first+i].f(x.to_f64())); }
            }, &a, &b, n, &mut out).unwrap();
            for (i, &v) in out.iter().enumerate() {
                equal(v, gauss_legendre(|x: T| T::from_f64(ps[i].f(x.to_f64())), a[i], b[i], n));
            } } }
    #[test] fn gauss_legendre_lanes_equal_scalar_f64() { catalog::<f64>(); }
    #[test] fn gauss_legendre_lanes_equal_scalar_f32() { catalog::<f32>(); }
    fn samples<T: Bits>() {
        let rows = common::replay::read_samples::<T>();
        for rule in ["trapezoid", "simpson"] {
            let mut groups = std::collections::BTreeMap::<_, Vec<_>>::new();
            for r in rows.iter().filter(|r| r.rule == rule) { groups.entry(r.y.len()).or_default().push(r); }
            for (n, group) in groups {
                let y: Vec<_> = (0..n).flat_map(|i| group.iter().map(move |r| r.y[i])).collect();
                let dx: Vec<_> = group.iter().map(|r| r.dx.unwrap()).collect();
                let mut out = vec![Ok(T::ZERO); group.len()];
                let batch = if rule == "trapezoid" { trapezoid_batch } else { simpson_batch };
                let scalar = if rule == "trapezoid" { trapezoid } else { simpson };
                batch(&y, group.len(), &dx, &mut out).unwrap();
                for (&v, r) in out.iter().zip(group) { equal(v, scalar(&r.y, r.dx.unwrap())); }
            } } }
    #[test] fn sampled_lanes_equal_scalar_f64() { samples::<f64>(); }
    #[test] fn sampled_lanes_equal_scalar_f32() { samples::<f32>(); }
    #[test] fn chunk_edges() {
        assert_eq!(BATCH_CHUNK, 64);
        for len in [0, 1, 63, 64, 65, 200] {
            let a = vec![0.0; len]; let b = vec![1.0; len]; let mut out = vec![Ok(0.0); len];
            gauss_legendre_batch(|first, xs, vs| {
                assert!(xs.len() <= BATCH_CHUNK); assert!(first + xs.len() <= len);
                for (&x, v) in xs.iter().zip(vs) { *v = x*x; }
            }, &a, &b, 7, &mut out).unwrap();
            for &v in &out { equal(v, gauss_legendre(|x| x*x, 0.0, 1.0, 7)); }
            for batch in [trapezoid_batch, simpson_batch] {
                batch(&vec![1.0; 4*len], len, &b, &mut out).unwrap();
                for &v in &out { equal(v, Ok(3.0)); }
            } } }
    #[test] fn edge_lanes() {
        let a = [f64::NAN, 0.0, 1.0, 2.0, 0.0]; let b = [1.0, f64::INFINITY, 1.0, -1.0, 1.0];
        let mut out = [Ok(0.0); 5]; let mut calls = 0;
        gauss_legendre_batch(|_, xs, vs| {
            calls += 1;
            for (i, (&x,v)) in xs.iter().zip(vs).enumerate() {
                if i < 3 || (i == 4 && calls > 2) { assert_eq!(x.to_bits(), 0.0_f64.to_bits()); }
                *v = if i == 4 && calls == 2 { f64::NAN } else { x };
            } }, &a, &b, 4, &mut out).unwrap();
        for (i, &v) in out.iter().enumerate() {
            let mut c = 0;
            equal(v, gauss_legendre(|x| { c+=1; if i == 4 && c == 2 { f64::NAN } else { x } }, a[i], b[i], 4));
        }
        for n in 0..=4 {
            let mut y = vec![1.0; n*3]; if n > 0 { y[1] = f64::NAN; }
            for d in [0.0, -1.0, 1.0] {
                let dx = [d, 1.0, f64::INFINITY];
                for (which, batch) in [trapezoid_batch, simpson_batch].into_iter().enumerate() {
                    let scalar = if which == 0 { trapezoid } else { simpson };
                    let mut out = [Ok(0.0); 3]; batch(&y, 3, &dx, &mut out).unwrap();
                    for k in 0..3 { let lane: Vec<_> = y.iter().skip(k).step_by(3).copied().collect(); equal(out[k], scalar(&lane, dx[k])); }
                } }
        } }
    #[test] fn invalid_order() {
        for n in [0, 21] {
            let mut out = [Ok(0.0); 3];
            gauss_legendre_batch(|_,_,_| panic!("called"), &[0.0, f64::NAN, 1.0], &[1.0;3], n, &mut out).unwrap();
            for &v in &out { equal(v, gauss_legendre(|x| x, 0.0, 1.0, n)); }
        }
    }
    #[test] fn layout_errors() {
        let mismatch = |argument, expected, found| Err(BatchError::LengthMismatch { argument, expected, found });
        let mut out = [Ok(0.0)];
        assert_eq!(gauss_legendre_batch(|_,_,_| panic!("called"), &[0.0], &[], 3, &mut out), mismatch("b",1,0));
        assert_eq!(gauss_legendre_batch(|_,_,_| panic!("called"), &[0.0], &[1.0], 3, &mut []), mismatch("out",1,0));
        for batch in [trapezoid_batch, simpson_batch] {
            assert_eq!(batch(&[],1,&[],&mut out), mismatch("dx",1,0));
            assert_eq!(batch(&[],1,&[1.0],&mut []), mismatch("out",1,0));
            for (y, series) in [(&[1.0][..],0), (&[1.0][..],2)] {
                assert_eq!(batch(y,series,&[],&mut []), Err(BatchError::SampleLayout { len:1, series }));
            } }
        let e = BatchError::SampleLayout { len: 1, series: 0 };
        assert_ne!(e.to_string(), ""); let _: &dyn core::error::Error = &e;
    }
    #[test] fn kernel_name() {
        let expected = "scalar";
        #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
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
    }
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_build_uses_scalar_kernel() {
    assert_eq!(ricemath_quad::batch::batch_kernel(), "scalar");
}
