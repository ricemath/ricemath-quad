# trapezoid_u
Signature: pub fn trapezoid_u<T: Float>(y: &[T], u_y: &[T], dx: T) -> Result<(T, T), Error<T>>

Uniform-grid trapezoid integral and its standard uncertainty for independent sample uncertainties.
I = dx sum w_i y_i; u = |dx| sqrt(sum w_i^2 u_i^2)

## Sources
- the text that asked for this function (first-order propagation of a linear sum, derived here); locator: missing; read: via; via: the text that asked for this function; the source was not read

## Validation routes
- Route O: the exact slope of the plain rule (the rule is linear in y), |u - 0.01 |slope|| <= 1e-12
  Test: tests/sampled_u_forms.rs
- Route X: the value is the plain result bit for bit
  Test: tests/sampled_u_forms.rs
- Route P: a negative uncertainty or a wrong length gives InvalidInput
  Test: tests/sampled_u_forms.rs

## Fixture rows
| entry | type | rows | largest error / tol |
| --- | --- | --- | --- |
| trapezoid | f64 | 64 | 6.121e-2 |
| trapezoid | f32 | 64 | 3.249e-2 |

## Limits
The fixture table measures the plain value, which this form returns bit for bit. Analytic derivative tests in tests/sampled_u_forms.rs check uncertainty propagation separately. The spacing is exact; only sample values have independent uncertainties.
