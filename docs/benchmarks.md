# Benchmarks of the batch API

## How to rerun

```
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Without `--features simd`, both batch runs use the scalar kernel:

```
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

## What is measured

- `gauss_legendre_batch`: order 20 over `lanes` intervals `[0, 1 + k / lanes]` of `f(x) = x * x * x - x`, a cheap callback.
- `trapezoid_batch` and `simpson_batch`: `lanes` series of 1 001 samples, `(i * 7 + k) % 13` as floats, `dx = 0.001`.
- Types f64 and f32; 64 and 4 096 lanes; median of 7 runs, in nanoseconds per lane (`--quick`: 64 lanes only, 3 runs).
- Ways: `scalar loop` (the scalar rule per lane), `batch scalar kernel` and `batch SIMD kernel` (`RICEMATH_QUAD_BATCH_KERNEL=scalar` or unset, each in a child process of the same binary).
- Before timing, each way checks that its results equal the scalar loop bit for bit.

Machine: x86_64, 2 logical CPUs, features: avx2 fma, kernel: x86-64-v3 avx2, rustc 1.100.0 (0ef1bc386 2026-11-09)

| function | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| gauss_legendre_batch | f64 | 64 | 32.7 | 33.2 | 36.7 | 0.90 |
| gauss_legendre_batch | f64 | 4096 | 32.6 | 33.7 | 36.6 | 0.92 |
| gauss_legendre_batch | f32 | 64 | 35.0 | 28.2 | 29.5 | 0.96 |
| gauss_legendre_batch | f32 | 4096 | 35.0 | 27.7 | 29.6 | 0.94 |
| trapezoid_batch | f64 | 64 | 1645.2 | 976.6 | 1051.9 | 0.93 |
| trapezoid_batch | f64 | 4096 | 1766.6 | 3056.8 | 2212.0 | 1.38 |
| trapezoid_batch | f32 | 64 | 1658.2 | 748.0 | 835.1 | 0.90 |
| trapezoid_batch | f32 | 4096 | 1718.5 | 1350.1 | 1389.2 | 0.97 |
| simpson_batch | f64 | 64 | 1070.7 | 765.5 | 777.1 | 0.98 |
| simpson_batch | f64 | 4096 | 1403.9 | 2176.3 | 2525.1 | 0.86 |
| simpson_batch | f32 | 64 | 1061.2 | 634.9 | 666.1 | 0.95 |
| simpson_batch | f32 | 4096 | 1108.7 | 1028.3 | 1153.6 | 0.89 |

The SIMD kernel is slower than the scalar kernel for: gauss_legendre_batch f64 64; gauss_legendre_batch f64 4096; gauss_legendre_batch f32 64; gauss_legendre_batch f32 4096; trapezoid_batch f64 64; trapezoid_batch f32 64; trapezoid_batch f32 4096; simpson_batch f64 64; simpson_batch f64 4096; simpson_batch f32 64; simpson_batch f32 4096.

The numbers vary per machine. The gate does not compare them. Every batch result equals the scalar rule bit for bit on every target.
