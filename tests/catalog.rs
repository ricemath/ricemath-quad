#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! Checks of the shared test catalog itself: it matches the problem fixtures, and each
//! function gives the probe values of the fixture.

#[expect(
    clippy::elidable_lifetime_names,
    clippy::float_cmp,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    clippy::unreadable_literal,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use common::catalog::{Class, PROBLEMS};
use common::replay::read_problems;

#[test]
fn catalog_matches_the_f64_fixture() {
    let rows = read_problems::<f64>();
    let ids: Vec<&str> = PROBLEMS.iter().map(|p| p.id).collect();
    let fixture: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, fixture);
    for (p, r) in PROBLEMS.iter().zip(&rows) {
        assert_eq!(p.family.name(), r.family, "{}", p.id);
        assert_eq!(p.params, r.params.as_slice(), "{}", p.id);
        assert_eq!((p.a, p.b), (r.a, r.b), "{}", p.id);
        assert_eq!(p.class.name(), r.class, "{}", p.id);
        assert_eq!(p.hard, r.hard, "{}", p.id);
    }
}

#[test]
fn functions_give_the_probe_values() {
    for (p, r) in PROBLEMS.iter().zip(read_problems::<f64>()) {
        for (x, y, t) in r.probes {
            let v = p.f(x);
            assert!(
                (v - y).abs() <= t,
                "{}: f({x}) = {v}, fixture {y} (t = {t})",
                p.id
            );
        }
    }
    for (p, r) in PROBLEMS.iter().zip(read_problems::<f32>()) {
        for (x, y, t) in r.probes {
            let v = f64::from(p.f(x) as f32);
            assert!(
                (v - y).abs() <= t,
                "{} f32: f({x}) = {v}, fixture {y} (t = {t})",
                p.id
            );
        }
    }
}

#[test]
fn the_catalog_has_every_class() {
    let classes = [
        Class::Smooth,
        Class::Peaked,
        Class::Oscillatory,
        Class::Endpoint,
        Class::Interior,
        Class::Discontinuous,
        Class::Infinite,
    ];
    for c in classes {
        let n = PROBLEMS.iter().filter(|p| p.class == c).count();
        assert!(n >= 3, "{}: {n} problems", c.name());
    }
    assert!((60..=120).contains(&PROBLEMS.len()));
}
