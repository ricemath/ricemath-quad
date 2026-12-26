# Methods of options.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## Options::tolerance

Definition: the tolerance on the error estimate at the value v is max(epsabs, epsrel |v|) (QUADPACK `errbnd`), in the units of the integral.

## Options::validate

Definition: checks that epsabs and epsrel are finite and at least 0, that `max_evaluations` is at least 1 and that not (epsabs <= 0 and epsrel < max(50 EPSILON, 0.5e-28)) (QUADPACK `ier = 6`). It returns `Error::InvalidInput` on the first fault.
