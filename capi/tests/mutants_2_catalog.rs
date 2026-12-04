//! Independent generated probes for the catalog callbacks used by binding tests.
// Reuse the existing callback module so its shared support retains its lint policy.
#[path = "../src/catalog.rs"]
mod callbacks;

use core::ptr;

fn number(text: &str) -> f64 {
    text.parse().unwrap()
}

#[test]
fn generated_probes_check_every_exported_catalog_integrand() {
    // Given generated oracle probes, when the C callbacks evaluate each problem,
    // then both precisions agree with the independent fixture tolerances.
    for (fixture, single) in [
        (include_str!("../../tests/fixtures/problems.tsv"), false),
        (include_str!("../../tests/fixtures/problems_f32.tsv"), true),
    ] {
        let rows = fixture.lines().filter(|line| !line.starts_with('#'));
        let mut count = 0_u32;
        for line in rows.skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            let probes = fields.last().unwrap();
            let mut index = count;
            let context = ptr::from_mut(&mut index).cast();
            for probe in probes.split(',') {
                let values: Vec<_> = probe.split(':').map(number).collect();
                let [x, expected, tolerance] = values.as_slice() else {
                    panic!("invalid generated probe: {probe}");
                };
                // SAFETY: context points to a live, aligned u32 for each call.
                let actual = unsafe { callbacks::rm_quad_catalog_f(*x, context) };
                let actual = if single {
                    // SAFETY: context points to the same live u32; x is a fixture f32.
                    f64::from(unsafe { callbacks::rm_quad_catalog_f_f32(*x as f32, context) })
                } else {
                    actual
                };
                assert!(
                    (actual - expected).abs() <= *tolerance,
                    "{}: {probe}, actual {actual}, single={single}",
                    fields.first().unwrap()
                );
            }
            count += 1;
        }
        assert_eq!(callbacks::rm_quad_catalog_len(), count);
    }
}

#[test]
fn step_includes_the_threshold_and_rejects_the_lower_neighbor() {
    // Given each generated step threshold, when x is at or adjacent to it,
    // then the C callback returns zero below it and one at and above it.
    let fixture = include_str!("../../tests/fixtures/problems.tsv");
    for (index, line) in fixture
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .enumerate()
    {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(1) != Some(&"step") {
            continue;
        }
        let threshold = number(fields.get(2).unwrap());
        let mut index = u32::try_from(index).unwrap();
        for (x, expected) in [
            (threshold.next_down(), 0.0_f64),
            (threshold, 1.0),
            (threshold.next_up(), 1.0),
        ] {
            // SAFETY: the context is a live, aligned index for the duration of the call.
            let actual =
                unsafe { callbacks::rm_quad_catalog_f(x, ptr::from_mut(&mut index).cast()) };
            assert_eq!(actual.to_bits(), expected.to_bits());
        }
    }
}

#[test]
fn invalid_catalog_context_returns_nan_in_both_precisions() {
    // SAFETY: null context is explicitly supported by these callbacks.
    assert!(unsafe { callbacks::rm_quad_catalog_f(0.5, ptr::null_mut()) }.is_nan());
    // SAFETY: null context is explicitly supported by these callbacks.
    assert!(unsafe { callbacks::rm_quad_catalog_f_f32(0.5, ptr::null_mut()) }.is_nan());
    for mut index in [callbacks::rm_quad_catalog_len(), u32::MAX] {
        let context = ptr::from_mut(&mut index).cast();
        // SAFETY: context is a live, aligned u32; invalid indices are supported.
        assert!(unsafe { callbacks::rm_quad_catalog_f(0.5, context) }.is_nan());
        // SAFETY: context is a live, aligned u32; invalid indices are supported.
        assert!(unsafe { callbacks::rm_quad_catalog_f_f32(0.5, context) }.is_nan());
    }
}
