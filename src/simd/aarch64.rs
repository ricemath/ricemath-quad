//! NEON lane arithmetic and bitwise checks against scalar kernels.
#[cfg(test)]
mod tests {
    #[cfg(not(feature = "std"))]
    extern crate std;
    macro_rules! compare { ($t:ident, $e:ident, $v:ident, $a:ident, $kernel:ident, $($arg:expr),*) => {
                        $e.copy_from_slice($a); $v.copy_from_slice($a);
                        crate::batch::kernel::$kernel($e, $($arg),*);
                        // SAFETY: NEON is enabled for this module; all slices are valid.
                        unsafe { super::$t::$kernel($v, $($arg),*); }
                        for (x, y) in $e.iter().zip($v.iter()) { assert_eq!(x.to_bits(), y.to_bits()); }
                    }; }

    macro_rules! check {
        ($name:ident, $t:ident, $bits:expr) => {
            #[test]
            fn $name() {
                let mut state = 0x1234_5678_9abc_def0_u64;
                for len in 1..=9 {
                    for iteration in 0..=(100_000 / len) {
                        let mut next = || {
                            state ^= state << 13;
                            state ^= state >> 7;
                            state ^= state << 17;
                            let v = $bits(state);
                            if v.is_finite() { v } else { $t::MAX }
                        };
                        let special = [
                            -0.0,
                            $t::from_bits(1),
                            -$t::from_bits(1),
                            $t::MAX,
                            -$t::MAX,
                            1.0,
                            -1.0,
                        ];
                        let a: [$t; 9] = core::array::from_fn(|i| {
                            if iteration == 0 {
                                special[i % 7]
                            } else {
                                next()
                            }
                        });
                        let b: [$t; 9] = core::array::from_fn(|i| {
                            if iteration == 0 {
                                special[(i + 1) % 7]
                            } else {
                                next()
                            }
                        });
                        let c: [$t; 9] = core::array::from_fn(|i| {
                            if iteration == 0 {
                                special[(i + 2) % 7]
                            } else {
                                next()
                            }
                        });
                        let (a, b, c) = (&a[..len], &b[..len], &c[..len]);
                        let mut expected = [0.0; 9];
                        let mut actual = expected;
                        let mut ep = expected;
                        let mut ap = expected;
                        let (e, v) = (&mut expected[..len], &mut actual[..len]);
                        crate::batch::kernel::gl_nodes(a, b, c[0], e, &mut ep[..len]);
                        // SAFETY: NEON is enabled for this module.
                        unsafe {
                            super::$t::gl_nodes(a, b, c[0], v, &mut ap[..len]);
                        }
                        for (x, y) in e.iter().zip(v.iter()) {
                            assert_eq!(x.to_bits(), y.to_bits());
                        }
                        assert_eq!(ep.map($t::to_bits), ap.map($t::to_bits));
                        compare!($t, e, v, a, gl_add_pair, c[0], b, c);
                        compare!($t, e, v, a, gl_add_centre, c[0], b);
                        compare!($t, e, v, a, trapezoid_add, a, b, c);
                        compare!($t, e, v, a, simpson_add, a, b, c);
                    }
                }
            }
        };
    }
    check!(direct_f64, f64, f64::from_bits);
    check!(direct_f32, f32, |s| f32::from_bits(
        u32::try_from(s & u64::from(u32::MAX)).unwrap()
    ));
}
