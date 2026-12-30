# Choose a numerical integration or sequence extrapolation function

Find Rust how-to guides for one-dimensional numerical integration (quadrature), sampled-data integration, and sequence-limit extrapolation.
Each guide gives a runnable public-API example, input units and ranges, error handling, validation, and pitfalls.

## What you can compute

These task groups follow the [README](../../README.md#what-you-can-compute).

- [Integrate a function over a finite interval](integrate-function-finite-interval.md): compute a definite integral with QUADPACK QAG/QAGS, Takahasi–Mori tanh-sinh, Romberg, or adaptive Simpson.
- [Integrate over infinite intervals](integrate-function-infinite-interval.md): compute an improper integral over a half-line or whole real line with QUADPACK QAGI, exp-sinh, or sinh-sinh.
- [Apply fixed Gauss quadrature rules](gauss-legendre-gauss-kronrod-quadrature.md): apply Gauss-Legendre or Gauss-Kronrod nodes on a single interval.
- [Integrate sampled data](integrate-sampled-data.md): integrate measurements with composite trapezoid or Simpson rules, including explicit uneven coordinates for trapezoid.
- [Extrapolate a sequence limit](extrapolate-sequence-limit.md): estimate a limit from successive approximations or partial sums with Wynn's epsilon algorithm.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): get an area and its standard uncertainty from measured data with a standard deviation for each value.

## Which function do I need?

| Question or search words | Public API | Guide |
| --- | --- | --- |
| How do I integrate a closure between finite bounds? Definite integral, adaptive quadrature, QUADPACK | `qags`, `qag` | [Finite intervals](integrate-function-finite-interval.md) |
| How do I choose a Gauss-Kronrod pair for adaptive subdivision? QAG | `qag`, `Pair` | [Finite intervals](integrate-function-finite-interval.md) |
| How do I integrate with endpoint singularities? Double exponential, tanh-sinh, Takahasi–Mori | `tanh_sinh`, `qags` | [Finite intervals](integrate-function-finite-interval.md) |
| How do I refine trapezoid sums or use adaptive Simpson? Richardson extrapolation, Romberg | `romberg`, `adaptive_simpson` | [Finite intervals](integrate-function-finite-interval.md) |
| How do I integrate to infinity? Improper integral, half-line, semi-infinite range | `qagi`, `exp_sinh` | [Infinite intervals](integrate-function-infinite-interval.md) |
| How do I integrate over the whole real line? Both tails, double exponential | `qagi`, `sinh_sinh` | [Infinite intervals](integrate-function-infinite-interval.md) |
| How do I use fixed Gaussian quadrature nodes? Gauss-Legendre, Gauss-Kronrod, single interval | `gauss_legendre`, `gauss_kronrod` | [Fixed Gauss rules](gauss-legendre-gauss-kronrod-quadrature.md) |
| How do I integrate a table of equally spaced measurements? Composite Simpson, trapezoidal rule, area under samples | `simpson`, `trapezoid` | [Sampled data](integrate-sampled-data.md) |
| How do I integrate uneven samples or explicit coordinates? Nonuniform spacing | `trapezoid_x` | [Sampled data](integrate-sampled-data.md) |
| How do I accelerate partial sums or estimate a sequence limit? Wynn epsilon, Shanks transformation, QUADPACK dqelg | `EpsilonTable::push` | [Sequence extrapolation](extrapolate-sequence-limit.md) |
| How do I get an area with its uncertainty from measured data? Standard deviation, error bar | `trapezoid_x_u`, `simpson_x_u` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

## Check inputs and results

For function signatures, shared types, tolerances, and convergence statuses, see the [root function index](../../README.md#find-an-integration-function) and [error handling](../../README.md#handle-errors-and-choose-inputs).
The [validation report](../validation-report.json) records the tested cases; it does not promise accuracy for an arbitrary input.
All README task groups above have a guide page.
