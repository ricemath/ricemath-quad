//! Coverage of the shared number-form index through the C boundary.
use std::process::Command;

#[test]
fn shared_index_and_generated_c_forms_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_forms_and_new_ratio_requests_are_rejected() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let script = r"
import runpy

g = runpy.run_path('tools/gen_c_number_forms.py')
outputs = g['outputs']
globals_ = outputs.__globals__
header = g['declarations']()
for missing in ('rm_quad_trapezoid_f32', 'rm_quad_trapezoid'):
    globals_['declarations'] = lambda: {k: v for k, v in header.items() if k != missing}
    try:
        outputs()
    except SystemExit as error:
        assert 'missing' in str(error), error
    else:
        raise AssertionError('coverage accepted a missing declaration: ' + missing)
globals_['declarations'] = lambda: header
reader = g['csv'].DictReader
rows = list(reader(open('docs/number-forms.tsv'), delimiter='\t'))
for row in rows:
    if row['function'] == 'trapezoid':
        row['ratio'] = 'rounded'
g['csv'].DictReader = lambda *args, **kwargs: rows
try:
    outputs()
except SystemExit as error:
    assert 'requested ratio' in str(error), error
else:
    raise AssertionError('coverage silently omitted a requested rounded ratio form')
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn single_precision_range_errors_preserve_the_output() {
    use ricemath_quad_capi::{
        RM_QUAD_INVALID_INPUT, rm_quad_error_kind, rm_quad_trapezoid, rm_quad_trapezoid_f32,
    };
    let mut double = 0.0;
    let mut single = 7.0_f32;
    // SAFETY: arrays and outputs are initialized, disjoint and valid for each call.
    let double_code = unsafe {
        rm_quad_trapezoid(
            [1.0, 1.0].as_ptr(),
            2,
            1e39,
            &raw mut double,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(double_code, 0);
    assert_eq!(double, 1e39);
    // SAFETY: the array and output are live and disjoint.
    let code = unsafe {
        rm_quad_trapezoid_f32(
            [1.0, 1.0].as_ptr(),
            2,
            f32::INFINITY,
            &raw mut single,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_quad_error_kind(code), RM_QUAD_INVALID_INPUT);
    assert_eq!(single, 7.0);
}
