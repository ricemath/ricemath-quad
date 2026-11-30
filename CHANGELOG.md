# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-friction seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Options`, `Integral`, `Status`, `Error`,
  `Workspace`.
- `gauss_legendre` (27 orders) and `gauss_kronrod` (the six QUADPACK pairs), with unit tests and
  the replay of every fixture row (f64 and f32). Node tables generated with mpmath and checked
  against the QUADPACK data statements.
- Stub modules and specs for the other 12 functions; a catalog of 82 test problems; fixtures for
  all of them with an mpmath oracle and scipy values; fixture and spec checks in the gate.
