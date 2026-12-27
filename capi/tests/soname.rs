//! Linux check: the shared library carries the SONAME `lib<name>.so`, and a program linked
//! with its full path records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_quad_capi.so";

/// Finds the built shared library in the profile folder (target/<profile>/) above this test binary.
fn built_library() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors()
        .map(|dir| dir.join(SHORT_NAME))
        .find(|candidate| candidate.is_file())
}

/// Lists the `Library soname:` and `Shared library:` values of `readelf -d`.
fn dynamic_entries(path: &Path, key: &str) -> Vec<String> {
    let Some(out) = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .ok()
    else {
        return Vec::new();
    };
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let start = line.find(key)? + key.len();
            let rest = &line[start..];
            let open = rest.find('[')?;
            let close = rest.rfind(']')?;
            Some(rest[open + 1..close].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = built_library();
    assert!(
        lib.is_some(),
        "no {SHORT_NAME} above the test binary: build the cdylib with `cargo build -p ricemath-quad-capi` first"
    );
    let Some(lib) = lib else {
        return;
    };
    let sonames = dynamic_entries(&lib, "Library soname:");
    assert_eq!(
        sonames,
        vec![SHORT_NAME.to_string()],
        "SONAME of {}",
        lib.display()
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = built_library();
    assert!(
        lib.is_some(),
        "no {SHORT_NAME} above the test binary: build the cdylib with `cargo build -p ricemath-quad-capi` first"
    );
    let Some(lib) = lib else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("quad-soname-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("empty.c");
    let prog = dir.join("empty");
    let written = std::fs::write(&src, "int main(void) { return 0; }\n");
    assert!(written.is_ok(), "write C source in {}", dir.display());
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let status = Command::new(&cc)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&prog)
        .status()
        .ok();
    assert!(
        status.is_some_and(|s| s.success()),
        "linking with the full path failed"
    );
    let needed = dynamic_entries(&prog, "Shared library:");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED list {needed:?} lacks {SHORT_NAME}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED list {needed:?} holds a path"
    );
}
