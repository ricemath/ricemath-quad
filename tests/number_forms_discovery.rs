//! Discovery checks for the number-form generator in a source checkout.

fn python(script: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // The unpacked crate includes tools/lint/, but not the generator or its lists.
    if !root.join("tools/gen_number_forms.py").is_file()
        || !root.join("docs/number-forms").is_dir()
    {
        eprintln!("number-form generator or lists absent; source-checkout check skipped");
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
        r"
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
",
    );
}

#[test]
fn check_rejects_empty_discovery_for_a_module_with_functions() {
    // Given a discovery failure, when checked, then an existing function cannot disappear silently.
    python(
        r"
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
",
    );
}

#[test]
fn module_lists_explain_missing_forms_and_examples_run_in_both_precisions() {
    // Given each listed function, when its complete example runs, then f64 and native f32 succeed.
    python(
        r#"
import csv
import re
import runpy
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

g = runpy.run_path('tools/gen_number_forms.py')
source = ['extern crate ricemath_quad as quad;', 'fn main() {']
for module in ('cubature', 'sampled'):
    path = Path(f'docs/number-forms/{module}.tsv')
    if not path.parent.is_dir():
        print('docs/number-forms/ is absent; list check skipped')
        raise SystemExit(0)
    rows = list(csv.DictReader(path.open(), delimiter='\t'))
    functions = g['read_module'](module)
    assert [row['function'] for row in rows] == [f.name for f in functions]
    for row in rows:
        assert '?' not in row.values(), row
        assert row['formula'] == '', row
        assert row['f64'] == 'yes' and row['f32'] == 'native', row
        for form in ('uncertain', 'ratio', 'integer'):
            if row[form] == '-':
                assert f'{form}:' in row['reason'], row
        assert row['example'], row
        for precision in ('f64', 'f32'):
            args = row['example'].replace('crate::', 'quad::').replace('f64', precision)
            call = f"quad::{module}::{row['function']}({args})"
            source += [f'let result: Result<_, quad::Error<{precision}>> = {call};',
                       f'assert!(result.is_ok(), "{module}::{row["function"]} {precision}");']
source.append('}')
# Cargo's compiler wrapper can put libraries in build/*/out instead of deps/.
artifacts = list(Path('target/debug').rglob('*.rlib'))
library = max((p for p in artifacts if re.match(r'libricemath_quad-[^.]+\.rlib', p.name)),
              key=lambda p: p.stat().st_mtime)
with TemporaryDirectory() as directory:
    program = Path(directory) / 'examples.rs'
    binary = Path(directory) / 'examples'
    program.write_text('\n'.join(source))
    command = ['rustc', '--edition=2024', str(program), '--extern',
               f'ricemath_quad={library}', '-o', str(binary)]
    for directory in sorted({p.parent for p in artifacts}):
        command += ['-L', f'dependency={directory}']
    subprocess.run(command, check=True)
    subprocess.run([str(binary)], check=True)
"#,
    );
}
