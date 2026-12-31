//! Regression tests for separate language gap files in temporary trees.

use std::path::Path;
use std::process::Command;

/// Run a gap scenario against the repository tool, without changing repository data.
fn scenario(body: &str) -> Result<(), Box<dyn std::error::Error>> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !tool.is_file() {
        assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
        return Ok(());
    }
    let setup = r#"
import os
import runpy
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

g = runpy.run_path(sys.argv[1])
read = g['read_gaps']
write = g['write_gaps']
check = g['check']
head = '# Functions of the C header that this language does not have yet. Write them; add no line.\n'
temporary = tempfile.TemporaryDirectory()
root = Path(temporary.name)
path = root / 'tools/language_gaps'
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", &format!("{setup}\n{body}")])
        .arg(tool)
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[test]
fn same_function_has_separate_sorted_language_files() -> Result<(), Box<dyn std::error::Error>> {
    scenario(
        r#"
lost = {('java', 'zeta'), ('java', 'alpha'), ('go', 'alpha')}
write(path, lost, [])
assert read(path) == lost
assert sorted(p.name for p in path.iterdir()) == ['go.txt', 'java.txt']
assert (path / 'java.txt').read_text() == head + 'alpha\nzeta\n'
assert (path / 'go.txt').read_text() == head + 'alpha\n'
"#,
    )
}

#[test]
fn write_removes_completed_functions_only_from_their_language()
-> Result<(), Box<dyn std::error::Error>> {
    scenario(
        r#"
write(path, {('java', 'alpha'), ('java', 'zeta'), ('go', 'alpha')}, [])
other = path / 'go.txt'
other.write_text(head + '# keep these bytes\nalpha\n')
other_bytes, other_time = other.read_bytes(), other.stat().st_mtime_ns
lost = {('java', 'zeta'), ('go', 'alpha')}
assert check(lost, [], read(path)) == ['java: alpha is there: run --write']
write(path, lost, [])
assert (path / 'java.txt').read_text() == head + 'zeta\n'
assert other.read_bytes() == other_bytes
assert other.stat().st_mtime_ns == other_time
write(path, {('go', 'alpha')}, [])
assert not (path / 'java.txt').exists()
assert other.read_bytes() == other_bytes
assert not check({('go', 'alpha')}, [], read(path))
"#,
    )
}

#[test]
fn existing_lists_never_gain_gaps_even_for_a_missing_language_file()
-> Result<(), Box<dyn std::error::Error>> {
    scenario(
        r#"
write(path, {('java', 'alpha')}, [])
write(path, {('java', 'alpha'), ('java', 'zeta'), ('go', 'alpha')}, [])
assert read(path) == {('java', 'alpha')}
assert not (path / 'go.txt').exists()
assert check({('go', 'alpha')}, [], set()) == ['go: alpha is absent']
write(path, set(), [])
assert list(path.iterdir()) == []
write(path, {('java', 'alpha')}, [])
assert list(path.iterdir()) == []
"#,
    )
}

#[test]
fn wrong_filenames_and_legacy_file_are_errors_in_check_and_write()
-> Result<(), Box<dyn std::error::Error>> {
    scenario(
        r#"
path.mkdir(parents=True)
for name in ['unknown.txt', 'java.md', 'java.txt.bak']:
    bad = path / name
    bad.write_text('alpha\n')
    for operation in [lambda: read(path), lambda: write(path, set(), [])]:
        try:
            operation()
        except ValueError as error:
            assert name in str(error)
        else:
            raise AssertionError('invalid filename was accepted')
    bad.unlink()
legacy = path.with_suffix('.txt')
legacy.write_text('alpha: java\n')
for operation in [lambda: read(path), lambda: write(path, set(), [])]:
    try:
        operation()
    except ValueError as error:
        assert 'git rm' in str(error)
        assert 'python3 -I tools/check_language_functions.py --write' in str(error)
    else:
        raise AssertionError('legacy file was accepted')
"#,
    )
}

#[test]
fn exceptions_and_existing_check_messages_remain_strict() -> Result<(), Box<dyn std::error::Error>>
{
    scenario(
        r#"
lost = {('java', 'alpha'), ('java', 'zeta')}
write(path, lost, [('java', 'z*', 'not applicable to this interface')])
assert read(path) == {('java', 'alpha')}
assert check(lost, [('java', 'z*', 'later')], read(path)) == ['java: z*: this is no reason: later']
assert check(set(), [('java', 'z*', 'specific reason')], set()) == ['java: z*: the exception is not necessary']
"#,
    )
}

#[test]
fn cli_reports_then_removes_a_completed_function() -> Result<(), Box<dyn std::error::Error>> {
    scenario(
        r#"
(root / 'tools').mkdir()
shutil.copyfile(sys.argv[1], root / 'tools/check_language_functions.py')
(root / 'capi/include').mkdir(parents=True)
(root / 'capi/include/quad.h').write_text('void rm_quad_alpha(void);')
(root / 'java').mkdir()
(root / 'java/Quad.java').write_text('alpha')
write(path, {('java', 'alpha')}, [])
command = [sys.executable, '-I', str(root / 'tools/check_language_functions.py')]
result = subprocess.run(command, capture_output=True, text=True, check=False)
assert result.returncode != 0 and 'java: alpha is there: run --write' in result.stderr
result = subprocess.run(command + ['--write'], capture_output=True, text=True, check=False)
assert result.returncode == 0, result.stderr
assert not (path / 'java.txt').exists()
assert subprocess.run(command, capture_output=True, check=False).returncode == 0
"#,
    )
}

#[test]
fn different_languages_complete_the_same_function_and_merge()
-> Result<(), Box<dyn std::error::Error>> {
    scenario(
        r#"
if shutil.which('git') is not None:
    environment = os.environ.copy()
    for key in list(environment):
        if key.startswith('GIT_'):
            del environment[key]
    environment.update(GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull)
    def git(*args):
        return subprocess.run(['git', '-C', str(root), *args], env=environment,
                              capture_output=True, text=True, check=True).stdout.strip()
    git('init', '-q')
    git('config', 'user.name', 'Gap test')
    git('config', 'user.email', 'gap-test@example.invalid')
    git('config', 'commit.gpgsign', 'false')
    git('config', 'core.hooksPath', os.devnull)
    lost = {('java', 'alpha'), ('go', 'alpha')}
    write(path, lost, [])
    git('add', 'tools')
    git('commit', '-qm', 'Initial gaps')
    base = git('rev-parse', 'HEAD')
    git('checkout', '-qb', 'first')
    write(path, {('go', 'alpha')}, [])
    git('add', '-u')
    git('commit', '-qm', 'Complete one language')
    git('checkout', '-qb', 'second', base)
    write(path, {('java', 'alpha')}, [])
    git('add', '-u')
    git('commit', '-qm', 'Complete another language')
    git('merge', '--no-edit', 'first')
    assert read(path) == set()
    assert not git('ls-files', '-u')
"#,
    )
}
