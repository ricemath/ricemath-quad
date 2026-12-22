//! Regression checks for the generated Rust table presentation.

#[test]
fn generated_table_literals_have_readable_digit_groups() {
    // Given generated tables, when inspecting float literals, then long digit runs are grouped.
    let source = include_str!("../src/generated/tables.rs");
    let mut count = 0;
    for line in source.lines() {
        let literal = line.trim().trim_end_matches(',');
        if !literal.contains('.') || !literal.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        count += 1;
        assert!(
            literal
                .split(|c: char| !c.is_ascii_digit())
                .all(|run| run.len() <= 3)
        );
        assert!(literal.replace('_', "").parse::<f64>().is_ok());
    }
    assert_eq!(count, 933);
}

#[test]
fn generated_table_docs_escape_code_identifiers() {
    // Given generated rustdoc, when naming code, then paths, types and routines use backticks.
    let source = include_str!("../src/generated/tables.rs");
    for line in source.lines().filter(|line| line.starts_with("//!")) {
        for (index, span) in line.split('`').enumerate() {
            if index % 2 == 0 {
                assert!(!span.contains("tools/oracle/"));
                assert!(!span.contains("f32"));
                assert!(!span.contains("f64"));
                assert!(!span.contains("dqk"));
            }
        }
    }
}

#[test]
fn emitter_reproduces_all_table_literals_and_documentation() {
    // Given table values, when running the presentation emitter, then all bits and docs survive.
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", EMITTER_CHECK])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let result = match result {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 could not start: {error}");
            return;
        }
    };
    assert!(
        result.status.success(),
        "the table emitter must reproduce the checked-in Rust source: {result:?}"
    );
}

// Exercise only the presentation functions: the gate needs no optional oracle packages.
const EMITTER_CHECK: &str = r"
import ast
import io
from pathlib import Path
import re

source = Path('src/generated/tables.rs').read_text()
module = ast.parse(Path('tools/oracle/rules.py').read_text())
selected = []
for node in module.body:
    if isinstance(node, ast.FunctionDef) and node.name in ('rust_float', 'write_rust'):
        selected.append(node)
    if isinstance(node, ast.Assign) and any(
        isinstance(target, ast.Name) and target.id in ('GL_ORDERS', 'KRONROD_GAUSS')
        for target in node.targets
    ):
        selected.append(node)
namespace = {'re': re, 'nearest': lambda value, precision: value}
# Postponed annotations avoid importing numerical packages used only by the oracle.
code = 'from __future__ import annotations\n' + ast.unparse(ast.Module(body=selected, type_ignores=[]))
exec(compile(code, '<emitter>', 'exec'), namespace)
arrays = {
    name: [float(value.strip().replace('_', '')) for value in body.split(',') if value.strip()]
    for name, body in re.findall(r'const (\w+): \[f64; \d+\] = \[(.*?)\];', source, re.S)
}
tables = {
    'gl': {n: (arrays[f'GL{n}_X'], arrays[f'GL{n}_W']) for n in namespace['GL_ORDERS']},
    'gk': {
        n: tuple(arrays[f'GK{2*n+1}_{suffix}'] for suffix in ('XGK', 'WGK', 'WG'))
        for n in namespace['KRONROD_GAUSS']
    },
}
header = [line.removeprefix('//! ').replace('`', '') for line in source.splitlines()[2:14]]

class Output(io.StringIO):
    def open(self, *args, **kwargs):
        return self

    def __exit__(self, *args):
        pass

output = Output()
namespace['Path'] = lambda path: output
namespace['write_rust']('unused', tables, header)
assert output.getvalue() == source, 'presentation emitter differs from generated tables'
# Include signed zero, scientific notation, and large integer mantissas absent from the tables.
for value in (0.0, -0.0, 1e-20, -1e20, 1234567.0):
    literal = namespace['rust_float'](value)
    assert float(literal.replace('_', '')).hex() == value.hex(), literal
    assert all(len(run) <= 3 for run in re.findall(r'\d+', literal)), literal
";
