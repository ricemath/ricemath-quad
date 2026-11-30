//! Observable boundaries of the adaptive routines.
use ricemath_quad::{Options, Pair, Status, Workspace, gauss_kronrod, qag::qag, qagi::qagi};

#[test]
fn qag_tolerance_exactly_at_initial_error() {
    let first = gauss_kronrod(|_: f64| 1.0, 0.0, 1.0, Pair::Gk21).unwrap();
    let mut options = Options::default();
    options.epsabs = first.abserr;
    options.epsrel = 0.0;
    let mut work = Workspace::<_, 50>::new();
    let r = qag(|_| 1.0, 0.0, 1.0, Pair::Gk21, &options, &mut work).unwrap();
    assert_eq!(r.value.to_bits(), 1.0_f64.to_bits());
    assert_eq!(r.abserr.to_bits(), first.abserr.to_bits());
    assert_eq!(
        (r.status, r.evaluations, r.steps),
        (Status::Converged, 21, 1)
    );
}

#[test]
fn qag_equal_children_preserve_partition_order() {
    let mut options = Options::default();
    options.epsabs = 1e-30;
    options.epsrel = 0.0;
    options.max_evaluations = 63;
    let mut work = Workspace::<_, 50>::new();
    let r = qag(
        |x: f64| (x - 0.5).abs(),
        0.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut work,
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), 0.25_f64.to_bits());
    assert_eq!(r.status, Status::EvaluationLimit);
    assert_eq!((r.evaluations, r.steps), (63, 2));
    let segments = work.segments();
    assert_eq!(segments[0].abserr.to_bits(), segments[1].abserr.to_bits());
    assert_eq!(
        (segments[0].a, segments[0].b, segments[0].level),
        (0.0, 0.5, 1)
    );
    assert_eq!(
        (segments[1].a, segments[1].b, segments[1].level),
        (0.5, 1.0, 1)
    );
    let expected = gauss_kronrod(|x: f64| (x - 0.5).abs(), 0.0, 0.5, Pair::Gk21).unwrap();
    assert_eq!(r.abserr.to_bits(), (2.0 * expected.abserr).to_bits());
    qag(libm::sqrt, 0.0, 1.0, Pair::Gk21, &options, &mut work).unwrap();
    assert_eq!(work.segments()[0].a, 0.0);
    assert!(work.segments()[0].abserr > work.segments()[1].abserr);
}

#[test]
fn qagi_rational_tails_and_reversals() {
    for (a, b, whole) in [
        (0.0, f64::INFINITY, false),
        (f64::NEG_INFINITY, 0.0, false),
        (f64::NEG_INFINITY, f64::INFINITY, true),
    ] {
        let mut options = Options::default();
        options.epsabs = 1e-10;
        options.epsrel = 0.0;
        let f = |x: f64| {
            let t = 1.0 / (1.0 + x.abs());
            t * t
        };
        let mut work = Workspace::<_, 50>::new();
        let r = qagi(f, a, b, &options, &mut work).unwrap();
        let reversed = qagi(f, b, a, &options, &mut Workspace::<_, 50>::new()).unwrap();
        assert_eq!(
            r.value.to_bits(),
            (if whole { 2.0_f64 } else { 1.0_f64 }).to_bits()
        );
        assert_eq!(r.status, Status::Converged);
        assert_eq!((r.evaluations, r.steps), (if whole { 30 } else { 15 }, 1));
        assert_eq!(r.steps as usize, work.len());
        assert!(r.abserr > 0.0 && r.abserr <= options.epsabs);
        assert_eq!(reversed.value.to_bits(), (-r.value).to_bits());
        assert_eq!(reversed.abserr.to_bits(), r.abserr.to_bits());
        assert_eq!(
            (reversed.status, reversed.evaluations, reversed.steps),
            (r.status, r.evaluations, r.steps)
        );
    }
}

#[test]
fn qag_roundoff_after_refinement() {
    for kind in 0..3 {
        let mut options = Options::default();
        options.epsabs = 1e-30;
        options.epsrel = 0.0;
        let mut work = Workspace::<_, 200>::new();
        let r = qag(
            |x: f64| match kind {
                0 => 1.0 + 0.001 * if x < 0.3 { -1.0 } else { 1.0 },
                1 => (x - 0.3).abs(),
                _ => libm::sqrt(x),
            },
            0.0,
            1.0,
            Pair::Gk21,
            &options,
            &mut work,
        )
        .unwrap();
        let exact = [1.0004, 0.29, 2.0 / 3.0][kind];
        assert_eq!(r.status, Status::Roundoff);
        assert!((r.value - exact).abs() <= r.abserr);
        assert!(r.abserr > options.epsabs);
        assert_eq!(r.evaluations, 21 * (2 * r.steps - 1));
        assert_eq!(r.steps as usize, work.len());
        assert_eq!(r.steps, [47, 31, 35][kind]);
        let reverse = qag(
            |x: f64| match kind {
                0 => 1.0 + 0.001 * if x < 0.3 { -1.0 } else { 1.0 },
                1 => (x - 0.3).abs(),
                _ => libm::sqrt(x),
            },
            1.0,
            0.0,
            Pair::Gk21,
            &options,
            &mut Workspace::<_, 200>::new(),
        )
        .unwrap();
        assert_eq!(reverse.value.to_bits(), (-r.value).to_bits());
        assert_eq!(reverse.abserr.to_bits(), r.abserr.to_bits());
        assert_eq!(
            (reverse.status, reverse.evaluations, reverse.steps),
            (r.status, r.evaluations, r.steps)
        );
    }
}

#[test]
fn qag_collapsed_interval_and_exact_error_boundary() {
    for (a, b) in [
        (1.0, 1.0 + 100.0 * f64::EPSILON),
        (0.0, 100.0 * f64::MIN_POSITIVE),
    ] {
        let cut = a + (b - a) * 0.3;
        let f = |x: f64| if x < cut { -1.0 } else { 1.0 };
        let mid = (a + b) * 0.5;
        let left = gauss_kronrod(f, a, mid, Pair::Gk21).unwrap();
        let right = gauss_kronrod(f, mid, b, Pair::Gk21).unwrap();
        let first = gauss_kronrod(f, a, b, Pair::Gk21).unwrap();
        // Match the public accumulated error, including its cancellation rounding.
        let boundary = first.abserr + (left.abserr + right.abserr - first.abserr);
        for equal in [false, true] {
            let mut options = Options::default();
            options.epsabs = if equal { boundary } else { boundary * 0.5 };
            options.epsrel = 0.0;
            let r = qag(
                f,
                a,
                b,
                Pair::Gk21,
                &options,
                &mut Workspace::<_, 50>::new(),
            )
            .unwrap();
            assert_eq!((r.evaluations, r.steps), (63, 2));
            assert_eq!(
                r.status,
                if equal {
                    Status::Converged
                } else {
                    Status::BadIntegrand
                }
            );
            assert_eq!(r.value.to_bits(), (left.result + right.result).to_bits());
            assert_eq!(r.abserr.to_bits(), (left.abserr + right.abserr).to_bits());
        }
    }
}

#[test]
fn qag_increasing_rule_errors() {
    let mut options = Options::default();
    options.epsabs = 1e-30;
    options.epsrel = 0.0;
    let mut calls = 0;
    let r = qag(
        |x: f64| {
            let batch = calls / 21;
            calls += 1;
            if batch == 0 {
                if x < 0.3 { -1e-15 } else { 1e-15 }
            } else {
                (batch as f64) * (1.0 + x)
            }
        },
        0.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut Workspace::<_, 100>::new(),
    )
    .unwrap();
    assert_eq!(
        (r.status, r.evaluations, r.steps),
        (Status::Roundoff, 1239, 30)
    );
    assert_eq!(calls, r.evaluations);
    assert!(r.value.is_finite() && r.abserr > options.epsabs);
}

#[test]
fn qag_guards_saturated_and_equal_child_errors() {
    for mode in 0..2 {
        let mut options = Options::default();
        options.epsabs = 1e-30;
        options.epsrel = 0.0;
        let mut calls = 0;
        let r = qag(
            |x: f64| {
                let batch = calls / 21;
                let node = calls % 21;
                calls += 1;
                if batch == 0 {
                    if x < 0.3 { -1e-15 } else { 1e-15 }
                } else if mode == 0 {
                    (if batch % 2 == 0 { -1.0 } else { 1.0 }) * (1.0 + x)
                } else if batch % 2 == 1 {
                    libm::pow(4.0, batch as f64) * (if node % 2 == 0 { -1.0 } else { 1.0 })
                } else {
                    1.0 + x
                }
            },
            0.0,
            1.0,
            Pair::Gk21,
            &options,
            &mut Workspace::<_, 50>::new(),
        )
        .unwrap();
        assert_eq!(
            (r.status, r.evaluations, r.steps),
            (Status::SubdivisionLimit, 2079, 50)
        );
        assert_eq!(calls, r.evaluations);
        assert!(r.abserr > options.epsabs);
    }
}

#[test]
fn qag_roundoff_is_invariant_under_binary_scaling() {
    let mut options = Options::default();
    options.epsabs = 1e-30;
    options.epsrel = 0.0;
    let r = qag(
        libm::sqrt,
        0.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut Workspace::<_, 100>::new(),
    )
    .unwrap();
    let scale = 1048576.0;
    options.epsabs *= scale;
    let scaled = qag(
        |x: f64| scale * libm::sqrt(x),
        0.0,
        1.0,
        Pair::Gk21,
        &options,
        &mut Workspace::<_, 100>::new(),
    )
    .unwrap();
    assert_eq!(scaled.value.to_bits(), (scale * r.value).to_bits());
    assert_eq!(scaled.abserr.to_bits(), (scale * r.abserr).to_bits());
    assert_eq!(
        (scaled.status, scaled.evaluations, scaled.steps),
        (r.status, r.evaluations, r.steps)
    );
}
