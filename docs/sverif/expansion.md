# Quad expansion plan after release 0.1 (QUAD-SVERIF-3-EXPAND)

Docs only. No code is written. Crate `ricemath-quad` is shelf row NUM-2 of the catalog.
Sources read: AGENTS.md, PLAN.md, PROVENANCE.md, the `pub use` lines of `src/lib.rs`, `spec/`.
SKIPPED: download of upstream docstrings (no network try was needed: the candidates below use
only the names of the upstream functions and the files already listed in PROVENANCE.md).
All licence entries are to be checked again by the row that starts the work. No reference value
is typed here; every fixture comes from `tools/oracle`.

State found in the repository: `qagp` has a spec (`spec/qagp.yaml`) although PLAN.md still lists
it as "later". `src/batch.rs` already holds `gauss_legendre_batch`, `trapezoid_batch`,
`simpson_batch`. Candidates below do not repeat them.

Size: one row = size m. A Rust function with spec, oracle and fixtures is 1 to 2 rows. Each done-bar
binding (C, wasm, Go, ctypes, pyo3) adds work; the column counts the Rust rows plus "+B" when the
bindings add about 1 row per candidate.

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `cumulative_trapezoid<T>(y: &[T], dx: T, out: &mut [T]) -> Result<(), Error<T>>` | Running integral of sampled data (scipy `cumulative_trapezoid`; frequent use) | scipy 1.16.3, BSD-3-Clause | X, P | 1 +B | none |
| 2 | Convenience | `cumulative_simpson<T>(y: &[T], dx: T, out: &mut [T])` | Running integral of higher order (scipy `cumulative_simpson`) | scipy 1.16.3, BSD-3-Clause | X, P | 1 +B | research on the even-n choice |
| 3 | Convenience | `romb_samples<T>(y: &[T], dx: T) -> Result<T, Error<T>>` | Samples at 2^k+1 points, no function to call (scipy `romb`) | scipy 1.16.3, BSD-3-Clause; Romberg 1955 | X, O | 1 +B | none |
| 4 | Convenience | `qag_to_digits<T,F>(f, a, b, digits: u32)` building `Options` from digits | Users think in digits, not epsrel (frequent use) | none (own design) | P | 1 | owner choice of defaults |
| 5 | Convenience | `qags_batch<T,F,const N>(f, ranges: &[(T,T)], opt, out: &mut [..])` | Many intervals, one options value (frequent use) | QUADPACK, public domain | O, P | 1 +B | none |
| 6 | Convenience | `integrate_period<T,F>(f, period: T, opt)` over one full period using the trapezoid rule on a periodic integrand | Fourier coefficients, averages (textbook: spectral accuracy of the periodic trapezoid rule) | textbook; no code | O, P | 1 | research |
| 7 | Sibling | `qng<T,F>(f, a, b, opt)` non-adaptive 10/21/43/87 rule | PLAN.md: "later"; still holds as a cheap first try | QUADPACK `dqng.f` (public domain); needs PROVENANCE row | O, X | 2 +B | PROVENANCE row, node tables by `tools/oracle` |
| 8 | Sibling | `qawo<T,F,const N>(f, a, b, omega, kind: Trig, opt, work)` | Oscillatory `cos(wx)`, `sin(wx)` weights; PLAN.md "later", still holds | QUADPACK `dqawo.f`, `dqc25f.f`, `dqawoe.f` (public domain) | O, X | 3 +B | Chebyshev moments, new generator problems |
| 9 | Sibling | `qawf<T,F,const N>(f, a, omega, kind, opt, work)` Fourier on `[a, inf)` | Fourier transforms; PLAN.md "later", depends on #8 | QUADPACK `dqawf.f`, `dqawfe.f` (public domain) | O, X | 2 +B | #8 first |
| 10 | Sibling | `qaws<T,F,const N>(f, a, b, alpha, beta, log: LogKind, opt, work)` | Endpoint singularities `(x-a)^alpha (b-x)^beta`; PLAN.md "later", holds | QUADPACK `dqaws.f`, `dqc25s.f` (public domain) | O, X | 3 +B | modified Chebyshev moments |
| 11 | Sibling | `qawc<T,F,const N>(f, a, b, c, opt, work)` Cauchy principal value | PV integrals in physics and Hilbert transforms; PLAN.md "later", holds | QUADPACK `dqawc.f`, `dqc25c.f` (public domain) | O, X | 2 +B | none |
| 12 | Sibling | `gauss_jacobi`, `gauss_laguerre`, `gauss_hermite` rules (`fn rule<T,const N>() -> ([T;N],[T;N])`) | Classical weights; PLAN.md "later", holds; catalog row NUM-2 names them | Golub-Welsch 1969 (paper); scipy `roots_*` (BSD-3-Clause, docs only) | O, X | 2 +B | generator for new tables in `tools/oracle` |
| 13 | Sibling | `QuadVec` vector-valued integrand `f(x, &mut [T;K])` on `qag` | PLAN.md "later"; users integrate several outputs at one cost | scipy `quad_vec` (BSD-3-Clause, docs only) | O, P | 2 +B | owner design (shared error rule) |
| 14 | Adjacent | `cubature2d<T,F>(f, rect, opt)` Genz-Malik multidimensional rule | Multidimensional integrals; owner of the topic: catalog crate `quad` (NUM-2) after 0.1, or a crate for cubature if the catalog splits it | Genz and Malik 1980 (paper); scipy `cubature` (BSD-3-Clause) | O, X | 4 +B | research; PLAN.md says "later" |
| 15 | Adjacent | `fast_gauss_legendre<T,const N>()` Hale-Townsend nodes for large N | Fast nodes beyond N = 1000; named in NUM-2 scope | Hale and Townsend 2013 (paper) | O | 2 | research; paper read first |
| 16 | Adjacent | `fejer1`, `fejer2`, `clenshaw_curtis<T,const N>()` nested rules | Nested rules for reuse of nodes; textbook | textbook; Waldvogel 2006 paper | O, X | 1 +B | none |
| 17 | Adjacent | ODE and interpolation quadrature (`cumulative` of splines) | Next topic for users; owner crate: the catalog crate for interpolation (not this one) | not scoped | - | - | owner of that crate |

Data with its own source terms: none. Candidates 12 and 14 need an owner check if tables are copied
from a library; the plan is to generate them with mpmath (BSD-3-Clause).

## Ranking (best first, use over size)

1. `cumulative_trapezoid` (#1), draft `docs/sverif/proposed/cumulative_trapezoid.yaml`. Decide: the output length (n or n-1) and the initial value.
2. `qng` (#7), draft `docs/sverif/proposed/qng.yaml`. Decide: a PROVENANCE row for `dqng.f`; node tables from the generator.
3. `romb_samples` (#3), draft `docs/sverif/proposed/romb_samples.yaml`. Decide: reject lengths other than 2^k+1 (proposed) or fall back.
4. `qag_to_digits` (#4), draft `docs/sverif/proposed/qag_to_digits.yaml`. Decide: whether `Options` makes it redundant.
5. `qawo` (#8), draft `docs/sverif/proposed/qawo.yaml`. Decide: the moment storage (const generic or caller slice).
6. `qags_batch` (#5). Decide: reuse the `BatchError` type of `src/batch.rs`.
7. `qawc` (#11). Decide: a new error code for the principal value, or none.
8. `cumulative_simpson` (#2). Decide: the even-n rule.
9. Classical Gauss rules (#12). Decide: tables from the generator only (AGENTS.md section 2).
10. `qaws` (#10), `qawf` (#9), `fejer`/`clenshaw_curtis` (#16). Decide: order after #8.
11. `quad_vec` (#13). Decide: shared or per-component error rule.
12. Periodic (#6), fast Gauss-Legendre (#15), cubature (#14). Decide: scope and the paper to read first.
13. #17. Decide: the owner crate.
