# Worked examples

These examples use different methods for common measurement tasks.

## Find energy from changing power

Power follows `P(t) = 2t` watts for 2 seconds. Integrate power over time to get energy in joules.

```rust
use ricemath_quad::{Options, Workspace, qags};

fn main() {
    let options = Options::<f64>::default();
    let mut workspace = Workspace::<f64, 50>::new();
    let energy = qags(|time| 2.0 * time, 0.0, 2.0, &options, &mut workspace).unwrap();
    assert!(energy.is_converged());
    println!("energy = {:.6} J", energy.value);
}
```

```python
import pyrmathquad as quad

result = quad.qags(lambda time: 2.0 * time, 0.0, 2.0)
assert result.status == quad.Status.CONVERGED
print(f"energy = {result.value:.6f} J")
```

```text
energy = 4.000000 J
```

This gives the energy supplied during the two-second interval.

## Total sampled flow

A pipe carries 2, 4, and 6 litres per second at ten-second intervals. Simpson's rule estimates the total volume from these readings.

```rust
use ricemath_quad::simpson;

fn main() {
    let flow = [2.0_f64, 4.0, 6.0];
    let volume = simpson(&flow, 10.0).unwrap();
    println!("volume = {:.3} L", volume);
}
```

```python
import pyrmathquad as quad

flow = [2.0, 4.0, 6.0]
volume = quad.simpson(flow, 10.0)
print(f"volume = {volume:.3f} L")
```

```text
volume = 80.000 L
```

This estimates the water that passed through the pipe during twenty seconds.

## Estimate a sequence limit

Three energy estimates approach 1 joule: 1.5, 1.25, and 1.125 joules. Apply Wynn's epsilon algorithm to estimate their limit.

```rust
use ricemath_quad::EpsilonTable;

fn main() {
    let mut table = EpsilonTable::<f64>::new();
    table.push(1.5);
    table.push(1.25);
    let estimate = table.push(1.125);
    println!("limit estimate = {:.6} J", estimate.value);
}
```

```python
import pyrmathquad as quad

estimate = quad.epsilon_limit([1.5, 1.25, 1.125])
print(f"limit estimate = {estimate.value:.6f} J")
```

```text
limit estimate = 1.000000 J
```

This gives a faster estimate of the final energy value from successive approximations.
