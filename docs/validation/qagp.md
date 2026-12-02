# qagp
Signature: pub fn qagp<T: Float, F: FnMut(T) -> T, const N: usize>(f: F, a: T, b: T, points: &[T], options: &Options<T>, work: &mut Workspace<T, N>) -> Result<Integral<T>, Error<T>>

Adaptive finite integration with supplied interior break points. Gk21 (21 calls per piece, 42 per bisection), global bisection and level-based epsilon extrapolation using the shared qags loop.

## Sources
- QUADPACK dqagpe (netlib, public domain); locator: missing; read: none

## Validation routes
- Route O: Closed forms at 60 digits checked by mpmath.quad over pieces; tests/data/qagp.tsv and qagp_f32.tsv: converged rows meet |value - o| <= tol; error rows give their errors.
  Test: tests/qagp.rs
- Route X: scipy.integrate.quad with points and limit=50; |value - x| <= tol + |x - o|.
  Test: tests/qagp.rs
- Route P: Reversed limits negate the value; empty points agree with qags; evaluations match calls, are multiples of 21 and stay within budget; invalid inputs and zero-length intervals are checked.
  Test: tests/qagp.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| qagp | f64 | 13 | 5.770e-5 |
| qagp | f32 | 13 | 3.083e-2 |

## Limits
None stated in the spec.
