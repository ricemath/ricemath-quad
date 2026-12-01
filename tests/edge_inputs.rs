#![doc = "Special floats, invalid shapes and bounded storage must never panic."]

use ricemath_quad::*;
use std::panic::{RefUnwindSafe, UnwindSafe};

fn no_panic<R>(name: &str, f: impl FnOnce() -> R + UnwindSafe) -> R {
    std::panic::catch_unwind(f).unwrap_or_else(|_| panic!("{name}: panicked"))
}

const NAMES: [&str; 15] = [
    "gauss_legendre",
    "gk15",
    "gk21",
    "gk31",
    "gk41",
    "gk51",
    "gk61",
    "qag",
    "qags",
    "tanh_sinh",
    "romberg",
    "adaptive_simpson",
    "qagi",
    "exp_sinh",
    "sinh_sinh",
];

fn run<T: Float>(
    id: usize,
    mut f: impl FnMut(T) -> T,
    a: T,
    b: T,
    o: &Options<T>,
) -> Result<Integral<T>, Error<T>> {
    let mut w = Workspace::<T, 50>::new();
    match id {
        0 => {
            let mut evaluations = 0;
            let value = gauss_legendre(
                |x| {
                    evaluations += 1;
                    f(x)
                },
                a,
                b,
                10,
            )?;
            Ok(Integral {
                value,
                abserr: T::ZERO,
                evaluations,
                steps: 1,
                status: Status::Converged,
            })
        }
        1..=6 => gauss_kronrod(f, a, b, Pair::ALL[id - 1]).map(|r| Integral {
            value: r.result,
            abserr: r.abserr,
            evaluations: r.evaluations,
            steps: 1,
            status: Status::Converged,
        }),
        7 => qag(f, a, b, Pair::Gk21, o, &mut w),
        8 => qags(f, a, b, o, &mut w),
        9 => tanh_sinh(f, a, b, o),
        10 => romberg(f, a, b, o),
        11 => adaptive_simpson(f, a, b, o),
        12 => qagi(f, a, b, o, &mut w),
        13 => exp_sinh(f, a, b, o),
        _ => sinh_sinh(f, o),
    }
}

fn invalid<T: Float, R: std::fmt::Debug>(r: Result<R, Error<T>>, reason: Option<&str>) {
    match r {
        Err(Error::InvalidInput { reason: actual }) => {
            if let Some(expected) = reason {
                assert_eq!(actual, expected);
            }
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

// Given each edge case, when the named routine runs, then its contract holds for both types.
fn edges<T: Float + UnwindSafe + RefUnwindSafe>(s: [T; 7], case: u8) {
    let [nan, inf, neg_inf, neg_zero, subnormal, max, _] = s;
    let o = Options::<T>::default();
    match case {
        0 => {
            for (id, name) in NAMES.iter().enumerate().take(12) {
                for v in s {
                    for (a, b) in [(v, T::ONE), (T::ONE, v)] {
                        let label = format!("{name} limits {a:?}, {b:?}");
                        if !v.is_finite() {
                            invalid(
                                no_panic(&label, || {
                                    run(id, |_| panic!("integrand called"), a, b, &o)
                                }),
                                None,
                            );
                        } else {
                            no_panic(&label, || run(id, |_| T::ONE, a, b, &o)).unwrap();
                        }
                    }
                }
                let r = no_panic(&format!("{name} -0, 0"), || {
                    run(id, |_| panic!("equal limits"), neg_zero, T::ZERO, &o)
                })
                .unwrap();
                assert_eq!((r.value, r.evaluations), (T::ZERO, 0));
                assert_eq!(T::ONE.copysign(r.value), T::ONE); // Positive zero.
                let r = no_panic(&format!("{name} subnormal width"), || {
                    run(id, |_| T::ONE, T::ZERO, subnormal, &o)
                })
                .unwrap();
                assert!(r.value.is_finite());
                // The documented arithmetic can overflow internally; no finite accuracy is promised.
                let r = no_panic(&format!("{name} -MAX, MAX"), || {
                    run(id, |x| x, -max, max, &o)
                });
                match r {
                    Ok(_) | Err(Error::InvalidInput { .. } | Error::NonFiniteValue { .. }) => {}
                    other => panic!("{other:?}"),
                }
            }
        }
        1 => {
            for id in [12, 13] {
                for (a, b) in [
                    (nan, inf),
                    (T::ZERO, nan),
                    (nan, T::ZERO),
                    (inf, nan),
                    (T::ZERO, T::ONE),
                ] {
                    invalid(
                        no_panic(&format!("{} {a:?}, {b:?}", NAMES[id]), || {
                            run(id, |_| panic!("invalid limits"), a, b, &o)
                        }),
                        None,
                    );
                }
            }
            assert!(
                matches!(no_panic("sinh_sinh NaN", || run(14, |_| nan, neg_inf, inf, &o)), Err(Error::NonFiniteValue { value, .. }) if value.is_nan())
            );
        }
        2 => {
            for (id, name) in NAMES.iter().enumerate() {
                let (a, b) = if id >= 12 {
                    (if id == 14 { neg_inf } else { T::ZERO }, inf)
                } else {
                    (T::ZERO, T::ONE)
                };
                for v in [nan, inf, neg_inf] {
                    match no_panic(&format!("{name} returns {v:?}"), || {
                        run(id, |_| v, a, b, &o)
                    }) {
                        Err(Error::NonFiniteValue { x, value }) => {
                            assert!(x.is_finite() && x >= a && x <= b);
                            assert!(if v.is_nan() {
                                value.is_nan()
                            } else {
                                value == v
                            });
                        }
                        r => panic!("{name}: expected NonFiniteValue, got {r:?}"),
                    }
                }
                assert_eq!(
                    no_panic(&format!("{name} returns -0"), || run(
                        id,
                        |_| neg_zero,
                        a,
                        b,
                        &o
                    ))
                    .unwrap()
                    .value,
                    T::ZERO
                );
            }
        }
        3 => {
            for field in 0..3 {
                for v in s {
                    let mut options = Options::default();
                    match field {
                        0 => options.epsabs = v,
                        1 => options.epsrel = v,
                        _ => options.max_evaluations = 0,
                    }
                    // With the other tolerance at default, every finite nonnegative value is valid.
                    let accepted = field != 2 && v.is_finite() && v >= T::ZERO;
                    assert_eq!(options.validate().is_ok(), accepted);
                    for (id, name) in NAMES.iter().enumerate().skip(7) {
                        let (a, b) = if id >= 12 {
                            (T::ZERO, inf)
                        } else {
                            (T::ZERO, T::ONE)
                        };
                        let r = no_panic(&format!("{name} option {field}={v:?}"), || {
                            run(id, |_| T::ZERO, a, b, &options)
                        });
                        if accepted {
                            assert!(r.unwrap().is_converged(), "{name} {options:?}");
                        } else {
                            assert_eq!(r, options.validate().map(|()| unreachable!()));
                        }
                    }
                }
            }
            let mut options = o;
            options.epsabs = neg_zero;
            options.epsrel = subnormal;
            invalid(
                options.validate(),
                Some("epsabs <= 0 needs epsrel >= max(50 * EPSILON, 0.5e-28)"),
            );
        }
        4 => {
            fn small<T: Float, const N: usize>(o: &Options<T>) {
                let mut w = Workspace::<T, N>::new();
                for r in [
                    qag(|x| x, T::ZERO, T::ONE, Pair::Gk21, o, &mut w),
                    qags(|x| x, T::ZERO, T::ONE, o, &mut w),
                    qagi(|x| (-x).exp(), T::ZERO, T::INFINITY, o, &mut w),
                ] {
                    match r {
                        Ok(r) => assert_eq!(r.status, Status::SubdivisionLimit),
                        Err(Error::InvalidInput { .. } | Error::NonFiniteValue { .. }) => {}
                        other => panic!("{other:?}"),
                    }
                }
            }
            no_panic("qag/qags/qagi workspace 0", || small::<T, 0>(&o));
            no_panic("qag/qags/qagi workspace 1", || small::<T, 1>(&o));
        }
        5 => {
            for n in (0..=130).chain([u32::MAX]) {
                if !GAUSS_LEGENDRE_ORDERS.contains(&n) {
                    invalid(
                        no_panic(&format!("gauss_legendre order {n}"), || {
                            gauss_legendre(|_| panic!("invalid order"), T::ZERO, T::ONE, n)
                        }),
                        None,
                    );
                }
            }
        }
        6 => {
            for rule in [trapezoid::<T>, simpson::<T>] {
                invalid(
                    no_panic("empty samples", || rule(&[], T::ONE)),
                    Some("at least one sample is required"),
                );
                for v in s {
                    for (y, dx) in [([v, T::ONE], T::ONE), ([T::ZERO, T::ONE], v)] {
                        let r = no_panic(&format!("sampled y={y:?}, dx={dx:?}"), || rule(&y, dx));
                        if !v.is_finite() {
                            invalid(r, Some("samples and spacing must be finite"));
                        } else {
                            assert_eq!(r.unwrap(), dx * (y[0] + y[1]) * T::HALF);
                        }
                    }
                    let r = no_panic(&format!("one sample {v:?}"), || rule(&[v], T::ONE));
                    if v.is_finite() {
                        assert_eq!(r.unwrap(), T::ZERO);
                    } else {
                        invalid(r, Some("samples and spacing must be finite"));
                    }
                }
            }
            invalid(
                no_panic("empty trapezoid_x", || trapezoid_x::<T>(&[], &[])),
                Some("at least one sample is required"),
            );
            for (x, y) in [
                (&[T::ZERO; 3][..], &[T::ONE; 2][..]),
                (&[T::ZERO; 2][..], &[T::ONE; 3][..]),
            ] {
                invalid(
                    no_panic("mismatched trapezoid_x", || trapezoid_x(x, y)),
                    Some("coordinates and samples must have equal lengths"),
                );
            }
            for v in s {
                for (x, y) in [
                    ([v, T::ONE], [T::ZERO, T::ONE]),
                    ([T::ZERO, T::ONE], [v, T::ONE]),
                ] {
                    let r = no_panic(&format!("trapezoid_x {x:?}, {y:?}"), || trapezoid_x(&x, &y));
                    if v.is_finite() {
                        assert_eq!(r.unwrap(), (x[1] - x[0]) * (y[0] + y[1]) * T::HALF);
                    } else {
                        invalid(r, Some("samples and spacing must be finite"));
                    }
                }
                let r = no_panic(&format!("trapezoid_x singleton {v:?}"), || {
                    trapezoid_x(&[v], &[T::ONE])
                });
                if v.is_finite() {
                    assert_eq!(r.unwrap(), T::ZERO);
                } else {
                    invalid(r, None);
                }
            }
            assert_eq!(
                no_panic("unsorted trapezoid_x", || trapezoid_x(
                    &[T::ONE, T::ZERO, T::ONE],
                    &[T::ONE; 3]
                ))
                .unwrap(),
                T::ZERO
            );
        }
        _ => {
            for v in s {
                for count in [0, 60] {
                    let r = no_panic(&format!("epsilon push {v:?} after {count}"), || {
                        let mut table = EpsilonTable::new();
                        for i in 0..count {
                            table.push(T::ONE / T::from_u32(i + 1));
                        }
                        let r = table.push(v);
                        assert!(table.len() <= 50);
                        r
                    });
                    if count == 0 {
                        assert!(if v.is_nan() {
                            r.value.is_nan()
                        } else {
                            r.value == v
                        });
                        // The roundoff floor overflows for infinite sequence values.
                        assert_eq!(
                            r.abserr,
                            if v.is_finite() || v.is_nan() {
                                T::MAX
                            } else {
                                inf
                            }
                        );
                    }
                    // Nonfinite sequence terms have no finite-error guarantee.
                    assert!(r.abserr.is_nan() || r.abserr >= T::ZERO);
                }
            }
        }
    }
}

macro_rules! edge_test {
    ($name:ident, $case:expr) => {
        #[test]
        fn $name() {
            edges(
                [
                    f64::NAN,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    -0.0,
                    f64::from_bits(1),
                    f64::MAX,
                    -f64::MAX,
                ],
                $case,
            );
            edges(
                [
                    f32::NAN,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    -0.0,
                    f32::from_bits(1),
                    f32::MAX,
                    -f32::MAX,
                ],
                $case,
            );
        }
    };
}
edge_test!(limits_special_values, 0);
edge_test!(infinite_limit_routines, 1);
edge_test!(integrand_returns_special_values, 2);
edge_test!(options_special_values, 3);
edge_test!(zero_and_small_workspace, 4);
edge_test!(gauss_legendre_orders, 5);
edge_test!(sampled_slices, 6);
edge_test!(epsilon_table_special_values, 7);
