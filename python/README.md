# pyrmathquad

Numerical integration in f64 and f32 for Python: QUADPACK QAG, QAGS and QAGI,
Gauss-Legendre, Gauss-Kronrod, double exponential rules, Romberg, adaptive
Simpson and the sampled trapezoid and Simpson rules. The wheel holds the C
library of the Rust crate `ricemath-quad` and binds it with ctypes, so results
have the same bits as the Rust core. No runtime dependency.

```sh
pip install pyrmathquad
```

```python
import pyrmathquad
```

Licence: MIT OR Apache-2.0.
