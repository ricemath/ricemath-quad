# Methods of workspace.rs

What each public function calculates and how the code does it. A section with a `Derivation:` or `Definition:` paragraph is complete by derivation or by definition; the others are complete through a read source. Gaps are in `docs/missing-citations.txt`.

## Workspace::new

Definition: Returns an empty work area. It sets every slot of the fixed array of `N` segments to zero (`a`, `b`, `result`, `abserr`, `level`) and sets the count `len` to 0. It evaluates no integrand.

## Workspace::capacity

Definition: Returns the constant `N`, the number of slots of the array (QUADPACK `limit`). It reads no stored data.

## Workspace::len

Definition: Returns the stored count `len`: the number of subintervals now in the partition.

## Workspace::is_empty

Definition: Returns true when `len` is 0, and false otherwise.

## Workspace::clear

Definition: Sets `len` to 0. The slots are not overwritten; they are not visible through `segments` after that.

## Workspace::segments

Definition: Returns the slice of the first `len` slots of the array. No copy is made.

## Workspace::largest_error

Definition: Returns the index of the stored segment with the largest `abserr`, or `None` when the work area is empty. The code scans the stored segments in order and replaces the best index only when `abserr` is strictly larger, so the first of equal maxima wins. It makes no sort.

## Workspace::sums

Definition: Returns the pair (sum of `result`, sum of `abserr`) over the stored segments, added in index order with the caller type `T`. An empty work area gives (0, 0).
