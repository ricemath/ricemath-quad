//! Observable contracts that pin comparison and arithmetic choices in the
//! double exponential rules, the batch Gauss-Legendre driver and the epsilon table.
use ricemath_quad::batch::gauss_legendre_batch;
use ricemath_quad::extrapolation::EpsilonTable;
use ricemath_quad::{Integral, Options, Status, exp_sinh, sinh_sinh, tanh_sinh};

type Rule = fn(&mut dyn FnMut(f64) -> f64, f64, f64, &Options<f64>) -> Integral<f64>;

fn run_tanh(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64, o: &Options<f64>) -> Integral<f64> {
    tanh_sinh(f, a, b, o).unwrap()
}
fn run_exp(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64, o: &Options<f64>) -> Integral<f64> {
    exp_sinh(f, a, b, o).unwrap()
}
fn run_sinh(f: &mut dyn FnMut(f64) -> f64, _a: f64, _b: f64, o: &Options<f64>) -> Integral<f64> {
    sinh_sinh(f, o).unwrap()
}

/// Find the minimum sufficient budget, including conservative node preflight;
/// smaller budgets stop and reported evaluation counts match actual calls.
fn budget_boundary(rule: Rule, f: fn(f64) -> f64, a: f64, b: f64) {
    let full = rule(&mut |x| f(x), a, b, &Options::default());
    assert_eq!(full.status, Status::Converged);
    let mut calls = 0;
    let counted = rule(
        &mut |x| {
            calls += 1;
            f(x)
        },
        a,
        b,
        &Options::default(),
    );
    assert_eq!(counted, full);
    assert_eq!(calls, full.evaluations);
    let mut o = Options::default();
    let (mut low, mut high) = (1, o.max_evaluations);
    while low < high {
        let mid = low + (high - low) / 2;
        o.max_evaluations = mid;
        if rule(&mut |x| f(x), a, b, &o).status == Status::Converged {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    o.max_evaluations = high;
    assert_eq!(rule(&mut |x| f(x), a, b, &o), full);
    for less in 1..high {
        o.max_evaluations = less;
        let mut n = 0;
        let r = rule(
            &mut |x| {
                n += 1;
                f(x)
            },
            a,
            b,
            &o,
        );
        assert!(n <= less);
        assert_eq!(r.evaluations, n);
        assert_eq!(r.status, Status::EvaluationLimit);
    }
}

fn square(x: f64) -> f64 {
    x * x
}
fn exp_pos(x: f64) -> f64 {
    libm::exp(x)
}
fn exp_neg(x: f64) -> f64 {
    libm::exp(-x)
}
fn exp_neg_shift(x: f64) -> f64 {
    libm::exp(-(x - 2.0))
}
fn gauss(x: f64) -> f64 {
    libm::exp(-x * x)
}

#[test]
fn tanh_sinh_budget_boundary_and_mirror() {
    budget_boundary(run_tanh, square, 0.0, 1.0);
    budget_boundary(run_tanh, square, -1.0, 1.0);
    budget_boundary(run_tanh, exp_pos, 1.0, 3.0);
    let o = Options::default();
    let up = run_tanh(&mut |x| x * x * x, 1.0, 3.0, &o);
    let down = run_tanh(&mut |x| x * x * x, 3.0, 1.0, &o);
    assert_eq!(up.value.to_bits(), (-down.value).to_bits());
    assert_eq!((up.evaluations, up.steps), (down.evaluations, down.steps));
    // R7: a roundoff-only cubic check, below the requested route tolerance.
    assert!((up.value - 20.0).abs() <= 32.0 * f64::EPSILON * 20.0);
}

#[test]
fn tanh_sinh_endpoint_power_either_end() {
    // Integrable power singularities at a zero endpoint and at a nonzero endpoint.
    let o = Options::default();
    for (a, b) in [
        (0.0, 1.0),
        (1.0, 2.0),
        (-2.0, -1.0),
        (-1.0, 0.0),
        (0.0, 4.0),
    ] {
        let exact = 2.0 * libm::sqrt(b - a);
        let at_lo = run_tanh(&mut |x| 1.0 / libm::sqrt(x - a), a, b, &o);
        let at_hi = run_tanh(&mut |x| 1.0 / libm::sqrt(b - x), a, b, &o);
        for r in [at_lo, at_hi] {
            assert_eq!(r.status, Status::Converged, "{a} {b}");
            assert!(
                (r.value - exact).abs() <= 0.5 * o.tolerance(exact),
                "{a} {b}: {}",
                r.value
            );
        }
    }
}

#[test]
fn tanh_sinh_equal_and_tiny_ranges_never_call_f() {
    let o = Options::default();
    let r = run_tanh(&mut |_| panic!("called"), 2.0, 2.0, &o);
    assert_eq!(
        (r.value, r.abserr, r.evaluations, r.steps),
        (0.0, 0.0, 0, 0)
    );
    assert_eq!(r.status, Status::Converged);
    // Adjacent floats hold no interior point: no call may happen.
    let hi = f64::from_bits(1.0_f64.to_bits() + 1);
    for (a, b) in [(1.0, hi), (hi, f64::from_bits(hi.to_bits() + 1))] {
        let r = run_tanh(&mut |_| panic!("called"), a, b, &o);
        assert_eq!(r.evaluations, 0);
    }
}

#[test]
fn exp_sinh_budget_boundary_and_direction() {
    budget_boundary(run_exp, exp_neg, 0.0, f64::INFINITY);
    budget_boundary(run_exp, exp_pos, f64::NEG_INFINITY, 0.0);
    budget_boundary(run_exp, exp_neg_shift, 2.0, f64::INFINITY);
    let o = Options::default();
    let up = run_exp(&mut |x| exp_neg(x), 0.0, f64::INFINITY, &o);
    let down = run_exp(&mut |x| exp_neg(x), f64::INFINITY, 0.0, &o);
    assert_eq!(up.value.to_bits(), (-down.value).to_bits());
    // R7: pow2ceil(2*(evaluations+4))*eps*l1 accounts for the weighted sum.
    let roundoff = |r: &Integral<f64>, l1: f64| {
        f64::from((2 * (r.evaluations + 4)).next_power_of_two()) * f64::EPSILON * l1
    };
    assert!((up.value - 1.0).abs() <= roundoff(&up, 1.0));
    let left = run_exp(&mut |x| exp_pos(x), f64::NEG_INFINITY, 0.0, &o);
    assert!((left.value - 1.0).abs() <= roundoff(&left, 1.0));
}

#[test]
fn sinh_sinh_budget_boundary_and_odd_symmetry() {
    budget_boundary(run_sinh, gauss, f64::NEG_INFINITY, f64::INFINITY);
    let o = Options::default();
    let root_pi = libm::sqrt(core::f64::consts::PI);
    let r = run_sinh(&mut |x| gauss(x), f64::NEG_INFINITY, f64::INFINITY, &o);
    assert!(
        // R7 weighted-sum roundoff bound, using l1 = sqrt(pi) for this positive function.
        (r.value - root_pi).abs()
            <= f64::from((2 * (r.evaluations + 4)).next_power_of_two()) * f64::EPSILON * root_pi
    );
    // An odd integrand integrates to zero; the sign of each side matters.
    let odd = run_sinh(&mut |x| x * gauss(x), f64::NEG_INFINITY, f64::INFINITY, &o);
    // R7: an absolute ulp bound for the exactly cancelling odd pair sum.
    assert!(odd.value.abs() <= 32.0 * f64::EPSILON);
    let reflected = sinh_sinh(|x: f64| gauss(-x), &o).unwrap();
    assert_eq!(reflected, r);
}

#[test]
fn gauss_legendre_batch_passes_chunk_start_index() {
    let n = 130_u32;
    let a: Vec<f64> = (0..n).map(|i| 1.0 + f64::from(i) * 0.01).collect();
    let b: Vec<f64> = a.iter().map(|x| x + 2.0).collect();
    let mut out = vec![Ok(0.0); n as usize];
    let mut firsts = Vec::new();
    gauss_legendre_batch(
        |first, x: &[f64], y: &mut [f64]| {
            if !firsts.contains(&first) {
                firsts.push(first);
            }
            for (y, x) in y.iter_mut().zip(x) {
                *y = x * x * x;
            }
        },
        &a,
        &b,
        5,
        &mut out,
    )
    .unwrap();
    assert_eq!(firsts, [0, 64, 128]);
    for ((a, b), o) in a.iter().zip(&b).zip(&out) {
        let exact = (b.powi(4) - a.powi(4)) / 4.0;
        assert!(
            // R1 for the positive cubic, five nodes: pow2ceil(2*(5+4)) = 32.
            (o.as_ref().unwrap() - exact).abs() <= 32.0 * f64::EPSILON * exact
        );
    }
}

#[test]
fn epsilon_table_error_is_never_negative() {
    let seq = [1.0, 2.0, 1.5, 1.8, 1.6, 1.7, 1.65, 1.68, 1.66, 1.67];
    let mut t = EpsilonTable::new();
    for v in seq {
        let e = t.push(v);
        assert!(e.abserr >= 0.0, "{} {}", e.value, e.abserr);
    }
}

#[cfg(feature = "std")]
fn scalar_test_command(
    executable: &std::path::Path,
    runner: Option<&str>,
) -> std::process::Command {
    if let Some(runner) = runner {
        // Cargo's environment runner syntax separates arguments by whitespace.
        let mut words = runner.split_whitespace();
        let mut command = std::process::Command::new(words.next().expect("empty Cargo runner"));
        command.args(words).arg(executable);
        command
    } else {
        std::process::Command::new(executable)
    }
}

#[cfg(feature = "std")]
#[test]
fn scalar_override_preserves_runner_arguments() {
    // Given a cross runner with a sysroot, the child must retain both arguments.
    let executable = std::path::Path::new("target/scalar-test");
    for (runner, sysroot) in [
        ("qemu-aarch64-static", "/usr/aarch64-linux-gnu"),
        ("qemu-riscv64-static", "/usr/riscv64-linux-gnu"),
        ("qemu-s390x-static", "/usr/s390x-linux-gnu"),
    ] {
        let spec = format!("{runner} -L {sysroot}");
        let command = scalar_test_command(executable, Some(&spec));
        assert_eq!(command.get_program(), runner);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["-L", sysroot, "target/scalar-test"]
        );
    }
    let direct = scalar_test_command(executable, None);
    assert_eq!(direct.get_program(), executable);
    assert_eq!(direct.get_args().count(), 0);
}

#[cfg(feature = "std")]
#[test]
fn scalar_override_selects_scalar_kernel() {
    // A fresh process gives the cached dispatch its first environment read.
    const CHILD: &str = "RICEMATH_QUAD_SCALAR_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(ricemath_quad::batch::batch_kernel(), "scalar");
        return;
    }
    // Reuse the Cargo runner on the Linux GNU cross targets. A direct exec
    // through binfmt loses QEMU's arguments, including its library sysroot.
    let target = match (std::env::consts::ARCH, std::env::consts::OS) {
        ("aarch64", "linux") => Some("AARCH64_UNKNOWN_LINUX_GNU"),
        ("riscv64", "linux") => Some("RISCV64GC_UNKNOWN_LINUX_GNU"),
        ("s390x", "linux") => Some("S390X_UNKNOWN_LINUX_GNU"),
        _ => None,
    };
    let runner = target
        .filter(|_| cfg!(target_env = "gnu"))
        .and_then(|target| std::env::var(format!("CARGO_TARGET_{target}_RUNNER")).ok());
    let executable = std::env::current_exe().unwrap();
    let status = scalar_test_command(&executable, runner.as_deref())
        .args(["--exact", "scalar_override_selects_scalar_kernel"])
        .env("RICEMATH_QUAD_BATCH_KERNEL", "scalar")
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(status.success(), "scalar override child failed: {status}");
}
