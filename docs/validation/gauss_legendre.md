# gauss_legendre
Signature: pub fn gauss_legendre<T: Float, F: FnMut(T) -> T>(

The n-point Gauss-Legendre rule on [a, b] for the orders 1 to 20, 24, 32, 40, 48, 64, 96, 128.
nodes: roots of P_n (Newton, mpmath at 90 digits); weights 2 / ((1 - x^2) P_n'(x)^2); sum hlgth * w * f(centr -+ hlgth x)

## Sources
- the Gauss-Legendre rule (Gauss 1814 and later texts); locator: missing; read: none
- tools/oracle/rules.py of this repository (the generator of the tables); locator: functions gauss_legendre, check_degree; read: direct

## Validation routes
- Route O: the rule in exact arithmetic at the float nodes (mpmath, 60 digits), tests/fixtures/rules.tsv and rules_f32.tsv, rows gl<n>; |y - o_rule| <= tol
  Test: tests/gauss_legendre.rs
- Route X: the Gauss part of each QUADPACK pair (same nodes, an independent table check in tools/oracle/rules.py) and the exact integrals of x^k (2n - 1 >= k)
  Test: tests/gauss_legendre.rs
- Route P: exactly n calls; reversed limits give the same bits with the sign changed; exact for x^k, k <= 2n - 1; not exact for x^(2n) (n <= 10)
  Test: tests/gauss_legendre.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| gl1 | f64 | 58 | 4.628e-1 |
| gl2 | f64 | 58 | 3.751e-1 |
| gl3 | f64 | 58 | 4.529e-1 |
| gl4 | f64 | 58 | 4.150e-1 |
| gl5 | f64 | 58 | 2.754e-1 |
| gl6 | f64 | 58 | 3.963e-1 |
| gl7 | f64 | 58 | 2.790e-1 |
| gl8 | f64 | 58 | 3.607e-1 |
| gl9 | f64 | 58 | 3.130e-1 |
| gl10 | f64 | 58 | 1.312e-1 |
| gl11 | f64 | 58 | 2.230e-1 |
| gl12 | f64 | 58 | 2.120e-1 |
| gl13 | f64 | 58 | 1.916e-1 |
| gl14 | f64 | 58 | 1.828e-1 |
| gl15 | f64 | 58 | 1.886e-1 |
| gl16 | f64 | 58 | 2.488e-1 |
| gl17 | f64 | 58 | 2.112e-1 |
| gl18 | f64 | 58 | 1.157e-1 |
| gl19 | f64 | 58 | 6.670e-2 |
| gl20 | f64 | 58 | 9.365e-2 |
| gl24 | f64 | 58 | 4.800e-2 |
| gl32 | f64 | 58 | 9.950e-2 |
| gl40 | f64 | 58 | 5.578e-2 |
| gl48 | f64 | 58 | 5.280e-2 |
| gl64 | f64 | 58 | 1.089e-2 |
| gl96 | f64 | 58 | 5.672e-2 |
| gl128 | f64 | 58 | 1.399e-2 |
| gl1 | f32 | 58 | 4.950e-1 |
| gl2 | f32 | 58 | 4.338e-2 |
| gl3 | f32 | 58 | 4.950e-1 |
| gl4 | f32 | 58 | 5.742e-2 |
| gl5 | f32 | 58 | 2.282e-2 |
| gl6 | f32 | 58 | 3.305e-2 |
| gl7 | f32 | 58 | 3.132e-2 |
| gl8 | f32 | 58 | 3.586e-2 |
| gl9 | f32 | 58 | 4.071e-2 |
| gl10 | f32 | 58 | 3.418e-2 |
| gl11 | f32 | 58 | 2.439e-2 |
| gl12 | f32 | 58 | 2.913e-2 |
| gl13 | f32 | 58 | 1.273e-2 |
| gl14 | f32 | 58 | 1.225e-2 |
| gl15 | f32 | 58 | 1.425e-2 |
| gl16 | f32 | 58 | 1.819e-2 |
| gl17 | f32 | 58 | 1.626e-2 |
| gl18 | f32 | 58 | 1.640e-2 |
| gl19 | f32 | 58 | 2.248e-2 |
| gl20 | f32 | 58 | 1.066e-2 |
| gl24 | f32 | 58 | 1.935e-2 |
| gl32 | f32 | 58 | 8.739e-3 |
| gl40 | f32 | 58 | 1.406e-2 |
| gl48 | f32 | 58 | 1.154e-2 |
| gl64 | f32 | 58 | 9.623e-3 |
| gl96 | f32 | 58 | 1.146e-2 |
| gl128 | f32 | 58 | 3.923e-3 |

## Limits
None stated in the spec.
