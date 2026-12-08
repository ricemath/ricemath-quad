//! Observable contracts that pin the mutants listed in
//! `docs/mutants/9-src-mod-tanh-sinh.md`: the exact budget count of the
//! `sinh_sinh` levels.
use core::cell::Cell;
use ricemath_quad::{Options, Status, sinh_sinh};

#[test]
fn sinh_sinh_level_count_is_exact_when_no_tail_stops() {
    // Given f(x) = 1 / (1 + |x|), every weighted term stays near or above
    // pi / 2, so no level stops early at a small tail term: a level calls f
    // once per counted node. When a budget is the smallest that lets one more
    // level run, then that level uses the whole budget: the count before the
    // level equals the calls made, and the calls never pass the budget.
    let mut previous_steps = 0;
    let mut transitions = 0;
    for budget in 1..=400_u32 {
        let calls = Cell::new(0_u32);
        let mut options = Options::default();
        options.max_evaluations = budget;
        let r = sinh_sinh(
            |x: f64| {
                calls.set(calls.get() + 1);
                1.0 / (1.0 + x.abs())
            },
            &options,
        )
        .unwrap();
        assert_eq!(r.status, Status::EvaluationLimit, "budget {budget}");
        assert_eq!(r.evaluations, calls.get(), "budget {budget}");
        assert!(r.evaluations <= budget, "budget {budget}: {r:?}");
        if r.steps > previous_steps {
            assert_eq!(r.evaluations, budget, "budget {budget}: {r:?}");
            transitions += 1;
        }
        previous_steps = r.steps;
    }
    // Levels 1 to 3 at least fit in a budget of 400.
    assert!(transitions >= 3, "{transitions}");
}
