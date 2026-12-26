# Methods of extrapolation.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## EpsilonTable::push

Appends a term to the epsilon table and returns the extrapolated limit and its error estimate (QUADPACK `dqelg`).

Equation: Wynn's epsilon algorithm, e(k+1, n) = e(k-1, n+1) + 1 / (e(k, n+1) - e(k, n)).

Steps the code does: store the term (`append`); build the new diagonal of the table; where two entries are nearly equal, cut the table (its length can fall); keep the last three results (`res3la`); the error estimate is the sum of the changes between them, at least 5 eps |value|; `abserr = T::MAX` means unknown. The table holds at most 50 elements.

Source: QUADPACK `dqelg`, read directly. The paper of Wynn (1956) is named in the spec; it was not read.

## EpsilonTable::append

Stores a term in the epsilon table without extrapolation, like `rlist2(numrl2) = area` in `qags`.

Steps: if the table holds 50 elements, drop the oldest two (this keeps the parity of the condensed table), then store the term at the end.

Source: QUADPACK `dqelg` and its use in `dqagse`, read directly.

## EpsilonTable

Definition: `new` makes an empty table, `len` is the number of stored elements and `is_empty` is `len() == 0`. They hold no formula.
