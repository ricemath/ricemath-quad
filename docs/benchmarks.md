# Benchmarks of the batch API

## How to rerun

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
| gauss_legendre_batch | f64 | 64 | 33.0 | 35.8 | 37.1 | 0.96 |
| gauss_legendre_batch | f64 | 4096 | 32.7 | 34.1 | 36.6 | 0.93 |
| gauss_legendre_batch | f32 | 64 | 35.5 | 28.1 | 30.0 | 0.94 |
| gauss_legendre_batch | f32 | 4096 | 36.7 | 27.8 | 29.8 | 0.93 |
| trapezoid_batch | f64 | 64 | 1668.9 | 963.5 | 1061.5 | 0.91 |
| trapezoid_batch | f64 | 4096 | 2143.0 | 3246.4 | 3624.8 | 0.90 |
| trapezoid_batch | f32 | 64 | 1657.9 | 744.2 | 837.9 | 0.89 |
| trapezoid_batch | f32 | 4096 | 1823.7 | 1976.9 | 2073.4 | 0.95 |
| simpson_batch | f64 | 64 | 1060.5 | 817.5 | 784.1 | 1.04 |
| simpson_batch | f64 | 4096 | 1512.2 | 2436.1 | 2763.6 | 0.88 |
| simpson_batch | f32 | 64 | 1089.9 | 682.2 | 672.4 | 1.01 |
| simpson_batch | f32 | 4096 | 1204.9 | 1928.8 | 1772.7 | 1.09 |

The SIMD kernel is slower than the scalar kernel for: gauss_legendre_batch f64 64; gauss_legendre_batch f64 4096; gauss_legendre_batch f32 64; gauss_legendre_batch f32 4096; trapezoid_batch f64 64; trapezoid_batch f64 4096; trapezoid_batch f32 64; trapezoid_batch f32 4096; simpson_batch f64 4096.

The numbers vary per machine. The gate does not compare them. Every batch result equals the scalar rule bit for bit on every target.
