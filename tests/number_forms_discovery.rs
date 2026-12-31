//! Discovery checks for the number-form generator in a source checkout.

fn python(script: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("tools/ is absent from the unpacked crate; generator check skipped");
        return;
    }
    let output = std::process::Command::new("python3")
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
fn discovery_covers_every_module_function_and_where_bounds() {
    // Given the source modules, when discovered, then every top-level function is counted.
    python(
        r#"
import runpy
import re
from pathlib import Path
from tempfile import TemporaryDirectory

g = runpy.run_path('tools/gen_number_forms.py')
read = g['read_module']
for module, count in [('cubature', 9), ('sampled', 16)]:
    text = Path(f'src/{module}.rs').read_text()
    expected = len(re.findall(r'^pub (?:const )?fn ', text, re.MULTILINE))
    assert len(read(module)) == expected == count, module

with TemporaryDirectory() as directory:
    root = Path(directory)
    (root / 'src').mkdir()
    read.__globals__['ROOT'] = root
    (root / 'src/probe.rs').write_text('''
pub fn inline<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &[T]) -> T { f(x) }
pub fn separate<T, F>(f: F, x: &[T]) -> T
where T: Float, F: FnMut(&[T]) -> T { f(x) }
''')
    inline, separate = read('probe')
    assert inline.generic and separate.generic
    assert inline.params == separate.params
    assert inline.result == separate.result == 'f64'
"#,
    );
}

#[test]
fn check_rejects_empty_discovery_for_a_module_with_functions() {
    // Given a discovery failure, when checked, then an existing function cannot disappear silently.
    python(
        r#"
import re
import runpy

g = runpy.run_path('tools/gen_number_forms.py')
check = g['check']
check.__globals__['FUNCTION'] = re.compile(r'(?!)')
try:
    check(complete=False)
except SystemExit as error:
    assert 'discover' in str(error).lower(), error
else:
    raise AssertionError('--check accepted empty discovery')
"#,
    );
}
