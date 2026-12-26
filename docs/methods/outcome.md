# Methods of outcome.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## Status

Definition: `ier` maps the status to the QUADPACK error code: Converged 0, SubdivisionLimit 1, Roundoff 2, BadIntegrand 3, NoConvergence 4, Divergent 5, EvaluationLimit 1.

## Integral

Definition: `is_converged` is true when the status is `Converged`.
