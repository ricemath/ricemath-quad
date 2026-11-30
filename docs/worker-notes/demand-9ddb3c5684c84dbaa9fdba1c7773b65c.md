Implement the exp-sinh and sinh-sinh infinite-range integration rows.
Read the plan, provenance, module contracts and replay helper before implementation.
Add replay and validation tests first and verify they fail against the stubs.
Implement incremental double-exponential levels within the assigned modules, then run the project gate.
The new replay tests failed with unresolved imports for both missing functions, as required; implementing nested trapezoid sums next.
Both implementations pass all f32/f64 oracle replays; added a conservative node count before each level so insufficient budgets preserve the previous complete level. Adding edge tests before the full gate.
