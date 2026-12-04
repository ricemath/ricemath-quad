//! Benchmark of the batch API: scalar loop, batch with the scalar kernel, batch with the SIMD kernel.
//! Enable `--features simd` for SIMD timings; without it the kernel is scalar.
//! Standard library only. Batch ways use child processes because kernel choice is cached.
use core::fmt::Write as _;
use core::hint::black_box;
use ricemath_quad::batch::{batch_kernel, gauss_legendre_batch, simpson_batch, trapezoid_batch};
use ricemath_quad::{Error, Float, gauss_legendre, simpson, trapezoid};
use std::io::Write as _;
use std::process::Command;
use std::time::Instant;

const SAMPLES: usize = 1001;
const ORDER: u32 = 20;
const CASES: [&str; 3] = ["gauss_legendre_batch", "trapezoid_batch", "simpson_batch"];
const TYPES: [&str; 2] = ["f64", "f32"];
const KERNEL_ENV: &str = "RICEMATH_QUAD_BATCH_KERNEL";
type Out<T> = Vec<Result<T, Error<T>>>;
trait Num: Float + From<f32> {
    fn bits(self) -> u64;
}
impl Num for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Num for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}
struct Data<T> {
    a: Vec<T>,
    b: Vec<T>,
    sample_major: Vec<T>,
    series_major: Vec<T>,
    dx: Vec<T>,
}
fn small(x: usize) -> Result<u16, String> {
    u16::try_from(x).map_err(|_| format!("{x} is too large"))
}
fn as_f64(x: usize) -> Result<f64, String> {
    u32::try_from(x)
        .map(f64::from)
        .map_err(|_| format!("{x} is too large"))
}
fn prepare<T: Num>(lanes: usize) -> Result<Data<T>, String> {
    let lane_count = f32::from(small(lanes)?);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for k in 0..lanes {
        a.push(T::ZERO);
        b.push(T::from(1.0 + f32::from(small(k)?) / lane_count));
    }
    let value = |i: usize, k: usize| -> Result<T, String> {
        let v = u8::try_from((i * 7 + k) % 13).map_err(|_| String::from("sample"))?;
        Ok(T::from(f32::from(v)))
    };
    let mut sample_major = Vec::new();
    for i in 0..SAMPLES {
        for k in 0..lanes {
            sample_major.push(value(i, k)?);
        }
    }
    let mut series_major = Vec::new();
    for k in 0..lanes {
        for i in 0..SAMPLES {
            series_major.push(value(i, k)?);
        }
    }
    Ok(Data {
        a,
        b,
        sample_major,
        series_major,
        dx: vec![T::from_f64(0.001); lanes],
    })
}
fn fresh<T: Num>(lanes: usize) -> Out<T> {
    (0..lanes).map(|_| Ok(T::ZERO)).collect()
}
fn cubic<T: Num>(x: T) -> T {
    x * x * x - x
}
fn run_loop<T: Num>(case: &str, d: &Data<T>, out: &mut Out<T>) {
    if case == CASES[0] {
        for ((o, &a), &b) in out.iter_mut().zip(&d.a).zip(&d.b) {
            *o = gauss_legendre(cubic, a, b, ORDER);
        }
        return;
    }
    for ((o, series), &dx) in out
        .iter_mut()
        .zip(d.series_major.chunks(SAMPLES))
        .zip(&d.dx)
    {
        *o = if case == CASES[1] {
            trapezoid(series, dx)
        } else {
            simpson(series, dx)
        };
    }
}
fn run_batch<T: Num>(case: &str, d: &Data<T>, out: &mut Out<T>) -> Result<(), String> {
    let result = if case == CASES[0] {
        let f = |_: usize, xs: &[T], vs: &mut [T]| {
            for (v, &x) in vs.iter_mut().zip(xs) {
                *v = cubic(x);
            }
        };
        gauss_legendre_batch(f, &d.a, &d.b, ORDER, out)
    } else if case == CASES[1] {
        trapezoid_batch(&d.sample_major, d.dx.len(), &d.dx, out)
    } else {
        simpson_batch(&d.sample_major, d.dx.len(), &d.dx, out)
    };
    result.map_err(|e| e.to_string())
}
fn same<T: Num>(x: &Result<T, Error<T>>, y: &Result<T, Error<T>>) -> bool {
    match (x, y) {
        (Ok(p), Ok(q)) => p.bits() == q.bits(),
        _ => false,
    }
}
fn median(runs: usize, reps: usize, lanes: usize, mut f: impl FnMut()) -> Result<f64, String> {
    let mut times = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        for _ in 0..reps {
            f();
        }
        times.push(start.elapsed().as_secs_f64() * 1e9 / (as_f64(reps)? * as_f64(lanes)?));
    }
    times.sort_by(f64::total_cmp);
    times
        .get(times.len() / 2)
        .copied()
        .ok_or_else(|| String::from("no runs"))
}
/// Measures one case; writes `row` lines for the loop and the batch way.
fn measure<T: Num>(
    ty: &str,
    case: &str,
    lanes: usize,
    runs: usize,
    w: &mut impl std::io::Write,
) -> Result<(), String> {
    let d = prepare::<T>(lanes)?;
    let (mut expected, mut got) = (fresh::<T>(lanes), fresh::<T>(lanes));
    run_loop(case, &d, &mut expected);
    run_batch(case, &d, &mut got)?;
    for (k, (x, y)) in expected.iter().zip(&got).enumerate() {
        if !same(x, y) {
            return Err(format!(
                "{case} {ty} lanes {lanes}: lane {k} differs from the scalar loop"
            ));
        }
    }
    let reps = (20_000 / lanes).max(1);
    let looped = median(runs, reps, lanes, || {
        run_loop(case, black_box(&d), black_box(&mut expected));
    })?;
    let mut failure = None;
    let batched = median(runs, reps, lanes, || {
        if let Err(e) = run_batch(case, black_box(&d), black_box(&mut got)) {
            failure = Some(e);
        }
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    writeln!(w, "row {case} {ty} {lanes} {looped} {batched}").map_err(|e| e.to_string())
}
fn child(quick: bool) -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    writeln!(out, "kernel {}", batch_kernel()).map_err(|e| e.to_string())?;
    let (runs, lane_counts) = if quick {
        (3, vec![64])
    } else {
        (7, vec![64, 4096])
    };
    for case in CASES {
        for ty in TYPES {
            for &lanes in &lane_counts {
                if ty == "f64" {
                    measure::<f64>(ty, case, lanes, runs, &mut out)?;
                } else {
                    measure::<f32>(ty, case, lanes, runs, &mut out)?;
                }
            }
        }
    }
    Ok(())
}
struct Row {
    key: String,
    looped: f64,
    batched: f64,
}
fn spawn(quick: bool, scalar: bool) -> Result<(String, Vec<Row>), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    cmd.arg("--child");
    if quick {
        cmd.arg("--quick");
    }
    if scalar {
        cmd.env(KERNEL_ENV, "scalar");
    } else {
        cmd.env_remove(KERNEL_ENV);
    }
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "child failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let (mut kernel, mut rows) = (String::new(), Vec::new());
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("kernel ") {
            name.clone_into(&mut kernel);
        } else if let Some(rest) = line.strip_prefix("row ") {
            let f: Vec<&str> = rest.split_whitespace().collect();
            if let [case, ty, lanes, looped, batched] = f[..] {
                let parse = |s: &str| s.parse::<f64>().map_err(|e| e.to_string());
                rows.push(Row {
                    key: format!("{case} | {ty} | {lanes}"),
                    looped: parse(looped)?,
                    batched: parse(batched)?,
                });
            }
        }
    }
    Ok((kernel, rows))
}
fn features() -> String {
    let mut list: Vec<&str> = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            list.push("avx2");
        }
        if std::arch::is_x86_feature_detected!("fma") {
            list.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        if std::arch::is_aarch64_feature_detected!("neon") {
            list.push("neon");
        }
    }
    if list.is_empty() {
        String::from("none")
    } else {
        list.join(" ")
    }
}
fn report(quick: bool, note: &str) -> Result<String, String> {
    let (_, scalar_rows) = spawn(quick, true)?;
    let (kernel, simd_rows) = spawn(quick, false)?;
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    let mut doc = String::new();
    let mut slower = Vec::new();
    let mut table = String::new();
    for simd in &simd_rows {
        let scalar = scalar_rows
            .iter()
            .find(|r| r.key == simd.key)
            .ok_or("missing row")?;
        let speed = scalar.batched / simd.batched;
        if speed < 1.0 {
            slower.push(simd.key.replace(" | ", " "));
        }
        let line = format!(
            "| {} | {:.1} | {:.1} | {:.1} | {:.2} |\n",
            simd.key, simd.looped, scalar.batched, simd.batched, speed
        );
        table.push_str(&line);
    }
    let e = |r: Result<(), core::fmt::Error>| r.map_err(|e| e.to_string());
    e(write!(
        doc,
        "# Benchmarks of the batch API\n\n\
         ## How to rerun\n\n\
         ```\ncargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n```\n\n\
         Without `--features simd`, both batch runs use the scalar kernel:\n\n\
         ```\ncargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n```\n\n\
         ## What is measured\n\n\
         - `gauss_legendre_batch`: order 20 over `lanes` intervals `[0, 1 + k / lanes]` of `f(x) = x * x * x - x`, a cheap callback.\n\
         - `trapezoid_batch` and `simpson_batch`: `lanes` series of 1 001 samples, `(i * 7 + k) % 13` as floats, `dx = 0.001`.\n\
         - Types f64 and f32; 64 and 4 096 lanes; median of 7 runs, in nanoseconds per lane \
         (`--quick`: 64 lanes only, 3 runs).\n\
         - Ways: `scalar loop` (the scalar rule per lane), `batch scalar kernel` and `batch SIMD kernel` \
         (`{KERNEL_ENV}=scalar` or unset, each in a child process of the same binary).\n\
         - Before timing, each way checks that its results equal the scalar loop bit for bit.\n\n\
         Machine: {}, {cpus} logical CPUs, features: {}, kernel: {kernel}, {note}\n\n\
         | function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |\n\
         |---|---|---|---|---|---|---|\n",
        std::env::consts::ARCH,
        features()
    ))?;
    doc.push_str(&table);
    if !slower.is_empty() {
        e(write!(
            doc,
            "\nThe SIMD kernel is slower than the scalar kernel for: {}.\n",
            slower.join("; ")
        ))?;
    }
    doc.push_str(
        "\nThe numbers vary per machine. The gate does not compare them. Every batch result equals the \
         scalar rule bit for bit on every target.\n",
    );
    Ok(doc)
}
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quick = args.iter().any(|a| a == "--quick");
    if args.iter().any(|a| a == "--child") {
        return child(quick);
    }
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let doc = report(quick, &value("--note").unwrap_or_default())?;
    if let Some(path) = value("--write") {
        std::fs::write(&path, &doc).map_err(|e| format!("{path}: {e}"))?;
    }
    std::io::stdout()
        .lock()
        .write_all(doc.as_bytes())
        .map_err(|e| e.to_string())
}
