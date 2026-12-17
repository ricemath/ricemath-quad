#![doc = "Deterministic mathematical properties of quadrature for both float types."]

use ricemath_quad::{
    Float, GAUSS_LEGENDRE_ORDERS, Integral, Options, Pair, Workspace,
    extrapolation::EpsilonTable,
    gauss_kronrod, gauss_legendre,
    qag::qag,
    sampled::{simpson, trapezoid, trapezoid_x},
};

const CASES: usize = 2000;
struct XorShift64(u64);
impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit_f64(&mut self) -> f64 {
        exact_f64(self.next_u64() >> 11) / exact_f64(1_u64 << 53)
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit_f64()
    }
    fn scalar<T: Float>(&mut self, lo: f64, hi: f64) -> T {
        T::from_f64(self.range(lo, hi))
    }
    fn interval<T: Float>(&mut self) -> (T, T) {
        let a: T = self.scalar(-4.0, 3.5);
        let b = self.scalar(a.to_f64() + 0.125, 4.0);
        (a, b)
    }
    fn polynomial<T: Float>(&mut self, degree: usize) -> Vec<T> {
        (0..=degree).map(|_| self.scalar(-1.0, 1.0)).collect()
    }
}

// Fixture form: 2*k*eps*resabs, k the smallest power of two >= 2*(points+4).
// For polynomials in x/4 on [-4,4], length*sum|coefficients| bounds resabs.
fn rule_tol<T: Float>(points: u32, resabs: T) -> T {
    T::from_u32(2 * (2 * (points + 4)).next_power_of_two()) * T::EPSILON * resabs
}
fn close<T: Float>(actual: T, expected: T, tol: T) {
    assert!(
        (actual - expected).abs() <= tol,
        "{}: actual={actual:?}, expected={expected:?}, tol={tol:?}",
        core::any::type_name::<T>()
    );
}
fn polynomial<T: Float>(p: &[T], x: T) -> T {
    let z = x / T::from_u32(4);
    p.iter().rev().fold(T::ZERO, |v, &c| v * z + c)
}
fn exact<T: Float>(p: &[T], a: T, b: T) -> T {
    // Analytic antiderivative differences in f64, without subtracting nearby powers.
    let za = a.to_f64() / 4.0;
    let zb = b.to_f64() / 4.0;
    let dz = (b.to_f64() - a.to_f64()) / 4.0;
    let mut difference = dz;
    let mut power_a = za;
    let mut sum = 0.0;
    for (i, c) in p.iter().enumerate() {
        sum += 4.0 * c.to_f64() * difference / f64::from(u32::try_from(i + 1).unwrap());
        difference = zb * difference + dz * power_a;
        power_a *= za;
    }
    T::from_f64(sum)
}
fn bound<T: Float>(p: &[T], a: T, b: T) -> T {
    p.iter().fold(T::ZERO, |v, c| v + c.abs()) * (b - a).abs()
}
fn adaptive<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T) -> Integral<T> {
    let r = qag(
        f,
        a,
        b,
        Pair::Gk21,
        &Options::default(),
        &mut Workspace::<_, 50>::new(),
    )
    .unwrap();
    assert!(r.is_converged(), "{r:?}");
    r
}
macro_rules! property {
    ($name:ident, $seed:expr, |$rng:ident, $ty:ident| $body:block) => {
        #[test]
        fn $name() {
            fn run<$ty: Float>() {
                let mut $rng = XorShift64($seed);
                $body
            }
            run::<f64>();
            run::<f32>();
        }
    };
}

// Gauss exactness: n nodes integrate every polynomial through degree 2n-1.
property!(
    gauss_legendre_is_exact_for_polynomials,
    0x12ab_45cd,
    |rng, T| {
        for &n in GAUSS_LEGENDRE_ORDERS.iter().filter(|&&n| n <= 20) {
            for case in 0..CASES {
                let degree = if case % 4 == 0 {
                    2 * n - 1
                } else {
                    u32::try_from(rng.next_u64() % u64::from(2 * n)).unwrap()
                };
                let p = rng.polynomial::<T>(degree as usize);
                let (a, b) = rng.interval();
                let v = gauss_legendre(|x| polynomial(&p, x), a, b, n).unwrap();
                close(v, exact(&p, a, b), rule_tol(n, bound(&p, a, b)));
            }
        }
    }
);

// Kronrod exactness: the extension is exact through 3n+1 (even n), 3n+2 (odd n).
property!(kronrod_is_exact_for_polynomials, 0x23bc_56de, |rng, T| {
    for pair in Pair::ALL {
        let n = pair.gauss_points();
        let max_degree = 3 * n + 1 + n % 2;
        for case in 0..CASES {
            let degree = if case % 4 == 0 {
                max_degree
            } else {
                u32::try_from(rng.next_u64() % u64::from(max_degree + 1)).unwrap()
            };
            let p = rng.polynomial::<T>(degree as usize);
            let (a, b) = rng.interval();
            let v = gauss_kronrod(|x| polynomial(&p, x), a, b, pair).unwrap();
            close(
                v.result,
                exact(&p, a, b),
                rule_tol(pair.kronrod_points(), bound(&p, a, b)),
            );
        }
    }
});

// Reversal: changing orientation negates the integral; symmetric rule sums are identical.
property!(reversed_limits_negate, 0x34cd_67ef, |rng, T| {
    for case in 0..CASES {
        let (a, b) = rng.interval();
        let s = rng.scalar::<T>(-3.0, 3.0);
        let f = |x: T| (s * x).exp();
        let n = GAUSS_LEGENDRE_ORDERS[case % GAUSS_LEGENDRE_ORDERS.len()];
        let v = gauss_legendre(f, a, b, n).unwrap();
        let r = gauss_legendre(f, b, a, n).unwrap();
        assert_eq!(r.to_f64().to_bits(), (-v).to_f64().to_bits());
        let pair = Pair::ALL[case % Pair::ALL.len()];
        let v = gauss_kronrod(f, a, b, pair).unwrap();
        let r = gauss_kronrod(f, b, a, pair).unwrap();
        assert_eq!(r.result.to_f64().to_bits(), (-v.result).to_f64().to_bits());
        assert_eq!(r.abserr.to_f64().to_bits(), v.abserr.to_f64().to_bits());
        let v = adaptive(f, a, b);
        let r = adaptive(f, b, a);
        close(
            r.value,
            -v.value,
            T::from_u32(2) * Options::default().tolerance(v.value),
        );
    }
});

// Linearity: weighted sums commute with linear combinations of integrands.
property!(linearity, 0x45de_7801, |rng, T| {
    for case in 0..CASES {
        let (a, b) = rng.interval();
        let p = rng.polynomial::<T>(7);
        let q = rng.polynomial::<T>(9);
        let alpha = rng.scalar::<T>(-2.0, 2.0);
        let beta = rng.scalar::<T>(-2.0, 2.0);
        let f = |x| alpha * polynomial(&p, x) + beta * polynomial(&q, x);
        let pb = alpha.abs() * bound(&p, a, b);
        let qb = beta.abs() * bound(&q, a, b);
        let n = GAUSS_LEGENDRE_ORDERS[case % GAUSS_LEGENDRE_ORDERS.len()];
        let expected = alpha * gauss_legendre(|x| polynomial(&p, x), a, b, n).unwrap()
            + beta * gauss_legendre(|x| polynomial(&q, x), a, b, n).unwrap();
        close(
            gauss_legendre(f, a, b, n).unwrap(),
            expected,
            rule_tol(n, pb) + rule_tol(n, qb) + rule_tol(n, pb + qb),
        );
        let pair = Pair::ALL[case % Pair::ALL.len()];
        let expected = alpha
            * gauss_kronrod(|x| polynomial(&p, x), a, b, pair)
                .unwrap()
                .result
            + beta
                * gauss_kronrod(|x| polynomial(&q, x), a, b, pair)
                    .unwrap()
                    .result;
        let n = pair.kronrod_points();
        close(
            gauss_kronrod(f, a, b, pair).unwrap().result,
            expected,
            rule_tol(n, pb) + rule_tol(n, qb) + rule_tol(n, pb + qb),
        );
    }
});

// Additivity: adjacent oriented integrals sum to the integral on their union.
property!(interval_additivity, 0x56ef_8912, |rng, T| {
    for case in 0..CASES {
        let (a, b) = rng.interval();
        let c = a + (b - a) * rng.scalar::<T>(0.05, 0.95);
        let s = rng.scalar::<T>(-3.0, 3.0);
        let f = |x: T| {
            if case % 2 == 0 {
                (s * x).exp()
            } else {
                (s * x).cos()
            }
        };
        let whole = adaptive(f, a, b);
        let left = adaptive(f, a, c);
        let right = adaptive(f, c, b);
        let resabs = (b - a)
            * if case % 2 == 0 {
                (s * a).exp().max((s * b).exp())
            } else {
                T::ONE
            };
        close(
            left.value + right.value,
            whole.value,
            whole.abserr + left.abserr + right.abserr + rule_tol(21, resabs),
        );
    }
});

// Affine scaling: substitution x=a+(b-a)t introduces the constant Jacobian b-a.
property!(affine_change_of_variable, 0x6701_9a23, |rng, T| {
    for _ in 0..CASES {
        let (a, b) = rng.interval();
        let p = rng.polynomial::<T>(12);
        let direct = gauss_legendre(|x| polynomial(&p, x), a, b, 20).unwrap();
        let mapped = (b - a)
            * gauss_legendre(|t| polynomial(&p, a + (b - a) * t), T::ZERO, T::ONE, 20).unwrap();
        let tol = rule_tol(20, bound(&p, a, b));
        close(direct, mapped, tol + tol);
    }
});

fn sampled_exact_tol<T: Float>(p: &[T], a: T, b: T, y: &[T], dx: T) -> T {
    // spec/simpson.yaml (route O): "the rule in exact arithmetic at the float samples".
    // Horner evaluation can cancel large terms before those samples are rounded.
    // For |x/4| <= 1, bound also covers evaluation and antiderivative roundoff.
    let sample_bound = y.iter().fold(T::ZERO, |s, v| s + v.abs()) * dx.abs();
    T::from_u32(16) * T::EPSILON * (sample_bound + bound(p, a, b))
}

// Given the cancelling cubic from the extended run, when sampled on its dyadic
// grid, then Simpson agrees with its integral within evaluation roundoff.
#[test]
fn sampled_rules_exact_cancellation_regression() {
    let a = f64::from_bits(0x3fec_e000_0000_0000);
    let dx = f64::from_bits(0x3fa2_0000_0000_0000);
    let p = [
        f64::from_bits(0xbfca_8525_9155_8d90),
        f64::from_bits(0x3fef_0d8a_f332_00cc),
        f64::from_bits(0xbfcd_90bd_44b7_56c8),
        f64::from_bits(0xbfe0_c870_c377_e91e),
    ];
    let b = a + 2.0 * dx;
    let y = [polynomial(&p, a), polynomial(&p, a + dx), polynomial(&p, b)];
    // Here dx = 9/256, so the exact sample rule has dyadic weights.
    // These samples also make all products and sums below exactly representable.
    let sample_integral = (3.0 * y[0] + 12.0 * y[1] + 3.0 * y[2]) / 256.0;
    assert_eq!(
        simpson(&y, dx).unwrap().to_bits(),
        sample_integral.to_bits()
    );
    for (start, end, spacing, samples) in [(a, b, dx, y), (b, a, -dx, [y[2], y[1], y[0]])] {
        close(
            simpson(&samples, spacing).unwrap(),
            exact(&p, start, end),
            sampled_exact_tol(&p, start, end, &samples, spacing),
        );
    }
    // The f32 rounding of the same cubic must stay within the same tolerance.
    let p32 = p.map(to_f32);
    let x32 = [to_f32(a), to_f32(a + dx), to_f32(b)];
    let y32 = x32.map(|x| polynomial(&p32, x));
    close(
        simpson(&y32, to_f32(dx)).unwrap(),
        exact(&p32, x32[0], x32[2]),
        sampled_exact_tol(&p32, x32[0], x32[2], &y32, to_f32(dx)),
    );
}

// Sampled exactness: trapezoids integrate lines, Simpson panels integrate cubics.
property!(sampled_rules_exact, 0x7812_ab34, |rng, T| {
    for case in 0..CASES {
        // A dyadic grid makes the represented coordinates exactly equally spaced.
        let a = T::from_f64(exact_f64(rng.next_u64() % 513) / 256.0 - 1.0);
        let dx = T::from_f64(exact_f64(6 + rng.next_u64() % 20) / 256.0)
            * if case % 2 == 0 { T::ONE } else { -T::ONE };
        let n = 3 + 2 * (case % 8);
        let x: Vec<T> = (0..n)
            .map(|i| a + T::from_u32(u32::try_from(i).unwrap()) * dx)
            .collect();
        for degree in [1, 3] {
            let p = rng.polynomial::<T>(degree);
            let y: Vec<T> = x.iter().map(|&x| polynomial(&p, x)).collect();
            let tol = sampled_exact_tol(&p, a, x[n - 1], &y, dx);
            let v = if degree == 1 {
                trapezoid(&y, dx)
            } else {
                simpson(&y, dx)
            }
            .unwrap();
            close(v, exact(&p, a, x[n - 1]), tol);
            if degree == 1 {
                close(trapezoid_x(&x, &y).unwrap(), v, tol);
            }
        }
    }
});

// Sample scaling: both sampled rules are weighted sums, hence homogeneous in y.
property!(sampled_rules_scale, 0x8923_bc45, |rng, T| {
    for case in 0..CASES {
        let n = 1 + case % 17;
        let y: Vec<T> = (0..n).map(|_| rng.scalar(-2.0, 2.0)).collect();
        let s = rng.scalar::<T>(-8.0, 8.0);
        let dx = rng.scalar::<T>(-0.5, 0.5);
        let scaled: Vec<T> = y.iter().map(|&v| s * v).collect();
        let tol = T::from_u32(4)
            * T::EPSILON
            * s.abs()
            * y.iter().fold(T::ZERO, |v, y| v + y.abs())
            * dx.abs();
        close(
            trapezoid(&scaled, dx).unwrap(),
            s * trapezoid(&y, dx).unwrap(),
            tol,
        );
        close(
            simpson(&scaled, dx).unwrap(),
            s * simpson(&y, dx).unwrap(),
            tol,
        );
    }
});

// Epsilon extrapolation: one Shanks transform eliminates the single geometric remainder.
property!(epsilon_table_geometric_limit, 0x9a34_cd56, |rng, T| {
    for case in 0..CASES {
        let r = if case % 100 == 0 {
            T::ZERO
        } else {
            rng.scalar::<T>(-0.9, 0.9)
        };
        let c = if case % 101 == 0 {
            T::ZERO
        } else {
            rng.scalar::<T>(-8.0, 8.0)
        };
        let mut table = EpsilonTable::<T>::new();
        table.push(c);
        let second = c + c * r;
        table.push(second);
        let result = table.push(second + c * r * r);
        close(
            result.value,
            c / (T::ONE - r),
            T::from_u32(64) * T::EPSILON * c.abs() / (T::ONE - r.abs()),
        );
    }
});

/// Converts an integer below 2^53 to `f64`; every value used here is exact.
#[expect(
    clippy::cast_precision_loss,
    reason = "callers pass integers of at most 2^53, which f64 holds exactly"
)]
fn exact_f64(v: u64) -> f64 {
    v as f64
}

/// Rounds an `f64` test value to `f32` on purpose, to test the `f32` path.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding to f32 is the behaviour under test"
)]
fn to_f32(v: f64) -> f32 {
    v as f32
}
