Mutants not caught before this row: 2; killed by this row: 1; listed as equivalent: 1.

# Mutants of `src/kronrod.rs` and `src/qagi.rs`

Killed: `src/kronrod.rs` `apply`, `resasc != T::ZERO && abserr != T::ZERO` to `||`, by
`constant_subnormal_integrand_keeps_a_nonzero_error_with_zero_resasc` in
`tests/mutants_8_kronrod_qagi.rs` (a constant integrand of `1e-310` on `[-1, 1]` with GK21 gives
`resasc == 0` and a nonzero raw error that the `50 * eps * resabs` floor does not replace).

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/qagi.rs` `qagi`, `let reversed = b < a;` | `<` to `<=` | The guard just above returns `Error::InvalidInput` when `a == b`, so at this line `b <= a` and `b < a` have the same value. |
