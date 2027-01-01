//! Runnable README and guide examples and checks for the documentation and metadata contracts.
#[path = "tool_present/mod.rs"]
mod tool_present;

// Cargo layouts can put executables in deps/ or a build-specific out/ directory.
fn readme_libraries() -> Vec<std::path::PathBuf> {
    fn libraries(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                libraries(&path, found);
            } else if path.extension().is_some_and(|e| e == "rlib") {
                found.push(path);
            }
        }
    }
    let executable = std::env::current_exe().unwrap();
    let profile = executable
        .ancestors()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n == "debug" || n == "release")
        })
        .unwrap();
    let mut artifacts = Vec::new();
    libraries(profile, &mut artifacts);
    artifacts
}

#[test]
fn readme_examples_run_with_printed_output() {
    use core::fmt::Write;
    use std::{fs, process::Command};
    if !tool_present::tool_present("rustc", "--version")
        || !tool_present::tool_present("cc", "--version")
    {
        return;
    }
    // Given README examples, when compiled and run, then every displayed output matches stdout.
    let readme = include_str!("../README.md");
    let mut source = String::new();
    let mut expected = String::new();
    let mut count = 0;
    for (i, block) in readme.split("```rust\n").skip(1).enumerate() {
        let (code, tail) = block.split_once("```").unwrap();
        let output = tail
            .split_once("```text\n")
            .unwrap_or_else(|| panic!("example {i} needs a printed output block"))
            .1
            .split_once("```")
            .unwrap()
            .0;
        assert!(code.contains("fn main()"), "example {i} must be complete");
        writeln!(
            source,
            "mod example_{i} {{\n{}\n}}",
            code.replacen("fn main()", "pub fn main()", 1)
        )
        .unwrap();
        write!(expected, "example {i}\n{output}").unwrap();
        count += 1;
    }
    assert!(count >= 23, "missing function examples");
    source.push_str("fn main() {\n");
    for i in 0..count {
        writeln!(source, "println!(\"example {i}\"); example_{i}::main();").unwrap();
    }
    source.push_str("}\n");
    let artifacts = readme_libraries();
    let library = artifacts
        .iter()
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("libricemath_quad-")
        })
        .max_by_key(|p| fs::metadata(p).unwrap().modified().unwrap())
        .unwrap();
    let dir = std::env::temp_dir().join(format!("ricemath-readme-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("examples.rs");
    let binary = dir.join("examples");
    fs::write(&input, source).unwrap();
    let mut compiler = Command::new("rustc");
    compiler
        .arg("--edition=2024")
        .arg(&input)
        .arg("--extern")
        .arg(format!("ricemath_quad={}", library.display()));
    let directories: std::collections::BTreeSet<_> =
        artifacts.iter().map(|p| p.parent().unwrap()).collect();
    for directory in directories {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", directory.display()));
    }
    let compilation = compiler.arg("-o").arg(&binary).output().unwrap();
    assert!(
        compilation.status.success(),
        "{}",
        String::from_utf8_lossy(&compilation.stderr)
    );
    let result = Command::new(&binary).output().unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
}

fn compile_and_compare_page_examples(source: String, expected: &str) {
    use std::{fs, process::Command};
    let artifacts = readme_libraries();
    let library = artifacts
        .iter()
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("libricemath_quad-")
        })
        .max_by_key(|p| fs::metadata(p).unwrap().modified().unwrap())
        .unwrap();
    let dir = std::env::temp_dir().join(format!("ricemath-worked-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("examples.rs");
    let binary = dir.join("examples");
    fs::write(&input, source).unwrap();
    let mut compiler = Command::new("rustc");
    compiler
        .arg("--edition=2024")
        .arg(&input)
        .arg("--extern")
        .arg(format!("ricemath_quad={}", library.display()));
    let directories: std::collections::BTreeSet<_> =
        artifacts.iter().map(|p| p.parent().unwrap()).collect();
    for directory in directories {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", directory.display()));
    }
    let compilation = compiler.arg("-o").arg(&binary).output().unwrap();
    assert!(
        compilation.status.success(),
        "{}",
        String::from_utf8_lossy(&compilation.stderr)
    );
    let result = Command::new(&binary).output().unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
}

#[test]
fn worked_examples_run_with_printed_output() {
    use core::fmt::Write;
    use std::fs;
    let page_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/examples.md");
    if !page_path.exists() {
        eprintln!("docs/pages is not present in unpacked crate; worked page check skipped");
        return;
    }
    if !tool_present::tool_present("rustc", "--version")
        || !tool_present::tool_present("cc", "--version")
    {
        return;
    }
    let page = fs::read_to_string(page_path).unwrap();
    let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
    let mut source = String::new();
    let mut expected = String::new();
    for (i, block) in blocks.iter().enumerate() {
        let (code, tail) = block.split_once("```").unwrap();
        let output = tail
            .split_once("```text\n")
            .unwrap_or_else(|| panic!("example {i} needs a printed output block"))
            .1
            .split_once("```")
            .unwrap()
            .0;
        assert!(code.contains("fn main()"), "example {i} must be complete");
        writeln!(
            source,
            "mod example_{i} {{\n{}\n}}",
            code.replacen("fn main()", "pub fn main()", 1)
        )
        .unwrap();
        write!(expected, "example {i}\n{output}").unwrap();
    }
    assert!(
        blocks.len() >= 3,
        "worked page needs at least three examples"
    );
    source.push_str("fn main() {\n");
    for i in 0..blocks.len() {
        writeln!(source, "println!(\"example {i}\"); example_{i}::main();").unwrap();
    }
    source.push_str("}\n");
    compile_and_compare_page_examples(source, &expected);
}

#[test]
fn readme_root_function_index() {
    // Given root exports, when the index is read, then every function links to its section.
    let readme = include_str!("../README.md");
    for line in include_str!("../src/lib.rs").lines() {
        if let Some(export) = line.strip_prefix("pub use ") {
            for name in export
                .rsplit_once("::")
                .unwrap()
                .1
                .trim_matches(['{', '}', ';'])
                .split(',')
                .map(str::trim)
            {
                if name.chars().next().is_some_and(char::is_lowercase) {
                    assert!(readme.contains(&format!("[`{name}`](#{name})")), "{name}");
                }
            }
        }
    }
    assert!(readme.contains("coordinate units"));
    assert!(readme.contains("integrand units"));
}

#[test]
fn package_and_repository_metadata_limits() {
    // Given package and repository metadata, when inspected, then search fields meet limits.
    let cargo = include_str!("../Cargo.toml");
    let metadata = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/metadata.toml"),
    )
    .unwrap();
    for (text, field, min, max) in [
        (cargo, "description", 1, 200),
        (metadata.as_str(), "description", 1, 350),
    ] {
        let line = text
            .lines()
            .find(|line| line.starts_with(&format!("{field} = ")))
            .unwrap();
        let value = line.split('"').nth(1).unwrap();
        assert!((min..=max).contains(&value.chars().count()));
    }
    for (text, field, min, max) in [
        (cargo, "keywords", 1, 5),
        (cargo, "categories", 1, 5),
        (metadata.as_str(), "topics", 1, 20),
        (metadata.as_str(), "search_phrases", 10, 20),
    ] {
        let line = text
            .lines()
            .find(|line| line.starts_with(&format!("{field} = ")))
            .unwrap();
        let values: Vec<_> = line.split('"').skip(1).step_by(2).collect();
        assert!((min..=max).contains(&values.len()));
        for value in values {
            if field == "categories" {
                assert!(["science", "mathematics", "no-std"].contains(&value));
            } else if field != "search_phrases" {
                assert!(
                    value
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                );
            }
        }
    }
}

#[test]
fn guide_pages_and_runnable_blocks() {
    // Given the README tasks, when opened, then each guide has a runnable example.
    let tests = include_str!("doc_examples.rs");
    for page in [
        "integrate-function-finite-interval",
        "integrate-function-infinite-interval",
        "gauss-legendre-gauss-kronrod-quadrature",
        "integrate-sampled-data",
        "extrapolate-sequence-limit",
    ] {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("docs/guide/{page}.md"));
        let guide = std::fs::read_to_string(path).unwrap();
        assert!(guide.lines().count() <= 70, "{page}");
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(section), "{page}: {section}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert!(!blocks.is_empty(), "{page}");
        for (index, block) in blocks.iter().enumerate() {
            // Given a guide block, when compared to its test, then the code stays identical.
            let code = block.split_once("```").unwrap().0;
            let signature = format!("fn {}_block_{}() {{\n", page.replace('-', "_"), index + 1);
            let body = tests
                .split_once(&signature)
                .unwrap()
                .1
                .split_once("\n}")
                .unwrap()
                .0;
            let normalize = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert_eq!(normalize(code), normalize(body), "{page}");
        }
    }
}

#[test]
fn gauss_legendre_gauss_kronrod_quadrature_block_1() {
    use ricemath_quad::{Pair, gauss_kronrod, gauss_legendre};
    let energy = gauss_legendre(|t: f64| t * t, 0.0, 1.0, 2).unwrap();
    let estimate = gauss_kronrod(|t: f64| t * t, 0.0, 1.0, Pair::Gk21).unwrap();
    assert!((energy - estimate.result).abs() <= estimate.abserr);
    assert_eq!(estimate.evaluations, 21);
    println!(
        "Gauss-Legendre = {energy} J; Gauss-Kronrod = {} J; estimated error = {} J",
        estimate.result, estimate.abserr
    );
}

#[test]
fn integrate_function_finite_interval_block_1() {
    use ricemath_quad::{Options, Workspace, qags};
    let options = Options::<f64>::default();
    let mut workspace = Workspace::<f64, 50>::new();
    let energy = qags(|t| t * t, 0.0, 1.0, &options, &mut workspace).unwrap();
    assert!(energy.is_converged());
    assert!((energy.value - 1.0 / 3.0).abs() <= options.tolerance(energy.value));
    println!(
        "energy = {} J; estimated absolute error = {} J",
        energy.value, energy.abserr
    );
}

#[test]
fn integrate_function_infinite_interval_block_1() {
    use ricemath_quad::{Options, Workspace, qagi};
    let options = Options::<f64>::default();
    let mut workspace = Workspace::<f64, 50>::new();
    let result = qagi(
        |x| 1.0 / (1.0 + x) / (1.0 + x),
        0.0,
        f64::INFINITY,
        &options,
        &mut workspace,
    )
    .unwrap();
    assert!(result.is_converged());
    assert!((result.value - 1.0).abs() <= options.tolerance(result.value));
    println!(
        "integral = {}; estimated absolute error = {} (dimensionless)",
        result.value, result.abserr
    );
}

#[test]
fn integrate_sampled_data_block_1() {
    use ricemath_quad::{simpson, trapezoid, trapezoid_x};
    let power = [0.0_f64, 1.0, 2.0]; // watts
    let time = [0.0_f64, 1.0, 2.0]; // seconds
    let dx = 1.0; // seconds between samples
    let energy = trapezoid(&power, dx).unwrap();
    assert_eq!(energy, 2.0);
    assert_eq!(trapezoid_x(&time, &power).unwrap(), energy);
    assert_eq!(simpson(&power, dx).unwrap(), energy);
    println!("energy = {energy} J");
}

#[test]
fn guide_edge_inputs() {
    // Given documented edge inputs, when integrated, then orientation and zero cases hold.
    use ricemath_quad::{Options, Workspace, qags, simpson, trapezoid_x};
    let zero = qags(
        |_| f64::NAN,
        1.0,
        1.0,
        &Options::default(),
        &mut Workspace::<f64, 50>::new(),
    )
    .unwrap();
    assert_eq!(zero.value, 0.0);
    assert_eq!(zero.evaluations, 0);
    assert_eq!(simpson(&[2.0_f64], 1.0).unwrap(), 0.0);
    assert_eq!(simpson(&[0.0_f64, 2.0], -1.0).unwrap(), -1.0);
    assert_eq!(trapezoid_x(&[1.0_f64, 1.0], &[2.0, 3.0]).unwrap(), 0.0);
}

#[test]
fn guide_index_covers_readme_tasks() {
    // Given README task groups, when following the index, then each has a guide and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    assert!(readme.contains("/docs/guide/index.md)"));
    let tasks = readme
        .split("#### What you can calculate")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    for link in tasks
        .split("](https://github.com/ricemath/ricemath-quad/blob/main/docs/guide/")
        .skip(1)
    {
        let page = link.split(')').next().unwrap();
        if page != "index.md" {
            assert!(root.join("docs/guide").join(page).is_file(), "{page}");
            assert!(index.matches(&format!("({page})")).count() >= 2, "{page}");
        }
    }
}

#[test]
fn readme_and_guide_links_resolve() {
    // Given README and guide links, when resolved relative to each page, then local targets exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().unwrap();
            // Existing external citations are preserved; all guide navigation is local.
            if target.starts_with("https://") {
                assert_eq!(page, root.join("README.md"));
                continue;
            }
            let path = target.split('#').next().unwrap();
            assert!(!path.contains("://"), "{target}");
            let resolved = if path.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(path)
            };
            assert!(resolved.exists(), "{}: {target}", page.display());
            let resolved = resolved.canonicalize().unwrap();
            assert!(resolved.starts_with(root));
            assert!(resolved.is_file() || resolved.is_dir());
        }
    }
}

#[test]
fn extrapolate_sequence_limit_block_1() {
    use ricemath_quad::EpsilonTable;
    let mut table = EpsilonTable::<f64>::new();
    let first = table.push(1.5);
    let second = table.push(1.25);
    assert_eq!(first.abserr, f64::MAX);
    assert_eq!(second.abserr, f64::MAX);
    let estimate = table.push(1.125);
    assert!((estimate.value - 1.0).abs() <= f64::EPSILON);
    assert_eq!(estimate.abserr, f64::MAX);
    println!(
        "limit estimate = {}; absolute error still unknown",
        estimate.value
    );
}

#[test]
fn public_precision_and_units_contract() {
    // Given crate docs, when checked, then precision conventions and coordinate units are explicit.
    let root = include_str!("../src/lib.rs");
    for required in [
        "caller type",
        "published coefficients",
        "f64",
        "f32",
        "coordinate units",
    ] {
        assert!(root.contains(required), "crate docs: {required}");
    }
}

#[test]
fn routine_docs_state_precision_and_source() {
    // Given routine rustdocs, when inspected per function, then each names arithmetic and sources.
    for (source, names) in [
        (include_str!("../src/gauss.rs"), &["gauss_legendre"][..]),
        (include_str!("../src/kronrod.rs"), &["gauss_kronrod"][..]),
        (include_str!("../src/qag.rs"), &["qag"][..]),
        (include_str!("../src/qags.rs"), &["qags", "qagp"][..]),
        (include_str!("../src/qagi.rs"), &["qagi"][..]),
        (include_str!("../src/tanh_sinh.rs"), &["tanh_sinh"][..]),
        (include_str!("../src/exp_sinh.rs"), &["exp_sinh"][..]),
        (include_str!("../src/sinh_sinh.rs"), &["sinh_sinh"][..]),
        (include_str!("../src/romberg.rs"), &["romberg"][..]),
        (
            include_str!("../src/adaptive_simpson.rs"),
            &["adaptive_simpson"][..],
        ),
        (
            include_str!("../src/sampled.rs"),
            &["trapezoid", "trapezoid_x", "simpson"][..],
        ),
    ] {
        for name in names {
            let signature = format!("pub fn {name}<");
            let preceding = source.split_once(&signature).unwrap().0;
            let usage = preceding.rsplit_once("/// # Usage").unwrap().1;
            assert!(usage.contains("caller type `T`"), "{name}");
            assert!(usage.contains(&format!("spec/{name}.yaml")), "{name}");
            assert!(usage.contains("units"), "{name}: units");
        }
    }
}

#[test]
fn unread_citations_keep_honest_read_status() {
    // Given source citations, when inspected, then unread texts and route labels stay distinct.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let spec = std::fs::read_to_string(&path).unwrap();
        for citation in spec.split("  - source: ").skip(1) {
            let citation = citation.split("validation:").next().unwrap();
            if citation.lines().any(|line| line.trim() == "read: none") {
                assert!(
                    citation.contains("locator: \"missing\"")
                        || citation.contains("behaviour only (route X); the source was not read")
                        || citation.contains("function trapezoid (numpy)"),
                    "{}",
                    path.display()
                );
            }
        }
    }
}

#[test]
fn binding_docs_preserve_precision_and_units() {
    // Given present bindings, when reading their docs, then core and host rounding are distinct.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["c-api", "wasm", "python", "perl", "go", "excel"] {
        let docs = std::fs::read_to_string(root.join(format!("docs/{name}.md"))).unwrap();
        for required in [
            "coordinate units",
            "integrand units",
            "caller type",
            "Callback arithmetic",
            "spec/*.yaml",
        ] {
            assert!(docs.contains(required), "{name}: {required}");
        }
    }
}

/// Public items that each need one executable example per precision (D6.2).
const PUBLIC_ITEMS: [&str; 33] = [
    "Float",
    "Options",
    "Error",
    "Integral",
    "Status",
    "Segment",
    "Workspace",
    "adaptive_simpson",
    "exp_sinh",
    "EpsilonTable",
    "Extrapolation",
    "GAUSS_LEGENDRE_ORDERS",
    "gauss_legendre",
    "Pair",
    "RuleEstimate",
    "gauss_kronrod",
    "qag",
    "qagi",
    "qags",
    "qagp",
    "romberg",
    "simpson",
    "trapezoid",
    "trapezoid_x",
    "sinh_sinh",
    "tanh_sinh",
    "gauss_legendre_batch",
    "trapezoid_batch",
    "simpson_batch",
    "batch_kernel",
    "BatchError",
    "BATCH_CHUNK",
    "VERSION",
];

// One example per public item, instantiated once per precision below.
macro_rules! item_examples {
    ($m:ident, $t:ty) => {
        mod $m {
            use ricemath_quad::batch::{
                BATCH_CHUNK, BatchError, batch_kernel, gauss_legendre_batch, simpson_batch,
                trapezoid_batch,
            };
            use ricemath_quad::{
                EpsilonTable, Error, Extrapolation, Float, GAUSS_LEGENDRE_ORDERS, Integral,
                Options, Pair, RuleEstimate, Segment, Status, VERSION, Workspace, adaptive_simpson,
                exp_sinh, gauss_kronrod, gauss_legendre, qag, qagi, qags, romberg, simpson,
                sinh_sinh, tanh_sinh, trapezoid, trapezoid_x,
            };
            type T = $t;
            // Allowance: the caller tolerance max(epsabs, epsrel |I|) of Options::tolerance.
            fn near(value: T, exact: T, o: &Options<T>) {
                assert!(
                    (value - exact).abs() <= o.tolerance(exact),
                    "{value} vs {exact}"
                );
            }
            #[test]
            fn example_float() {
                assert_eq!(
                    <T as Float>::from_f64(0.5).to_bits(),
                    <T as Float>::HALF.to_bits()
                );
                assert_eq!(<T as Float>::MANTISSA_DIGITS, T::MANTISSA_DIGITS);
            }
            #[test]
            fn example_options() {
                let o = Options::<T>::default();
                assert_eq!(o.validate(), Ok(()));
                assert!(o.tolerance(1.0) >= o.epsrel);
            }
            #[test]
            fn example_error() {
                let e = gauss_kronrod(|_: T| T::NAN, 0.0, 1.0, Pair::Gk15).unwrap_err();
                assert!(matches!(e, Error::NonFiniteValue { .. }));
            }
            #[test]
            fn example_integral() {
                let o = Options::<T>::default();
                let r: Integral<T> =
                    qags(|x| x, 0.0, 2.0, &o, &mut Workspace::<T, 50>::new()).unwrap();
                assert!(r.is_converged());
                near(r.value, 2.0, &o);
            }
            #[test]
            fn example_status() {
                let o = Options::<T>::default();
                let r = qag(
                    |x| x,
                    0.0,
                    1.0,
                    Pair::Gk21,
                    &o,
                    &mut Workspace::<T, 50>::new(),
                );
                assert_eq!(r.unwrap().status, Status::Converged);
                assert_eq!(Status::Converged.ier(), 0);
            }
            #[test]
            fn example_segment() {
                let mut w = Workspace::<T, 50>::new();
                let o = Options::<T>::default();
                let r = qag(|x: T| x.sqrt(), 0.0, 1.0, Pair::Gk21, &o, &mut w).unwrap();
                let parts: &[Segment<T>] = w.segments();
                assert!(!parts.is_empty());
                let total: T = parts.iter().map(|s| s.result).sum();
                // Allowance: qag value is the segment sum; one eps |I| per addition.
                let k = T::from_u32(u32::try_from(parts.len()).unwrap());
                assert!((total - r.value).abs() <= k * T::EPSILON * r.value.abs());
            }
            #[test]
            fn example_workspace() {
                let mut w = Workspace::<T, 50>::new();
                assert_eq!(w.capacity(), 50);
                assert!(w.is_empty());
                qags(|x| x * x, 0.0, 1.0, &Options::default(), &mut w).unwrap();
                assert!(!w.is_empty());
                w.clear();
                assert_eq!(w.len(), 0);
            }
            #[test]
            fn example_adaptive_simpson() {
                let o = Options::<T>::default();
                near(
                    adaptive_simpson(|x| x * x, 0.0, 3.0, &o).unwrap().value,
                    9.0,
                    &o,
                );
            }
            #[test]
            fn example_exp_sinh() {
                let o = Options::<T>::default();
                let r = exp_sinh(|x: T| (-x).exp(), 0.0, T::INFINITY, &o).unwrap();
                near(r.value, 1.0, &o);
            }
            #[test]
            fn example_epsilon_table() {
                let mut table = EpsilonTable::<T>::new();
                for v in [1.5, 1.25, 1.125] {
                    table.push(v);
                }
                assert_eq!(table.len(), 3);
            }
            #[test]
            fn example_extrapolation() {
                let mut table = EpsilonTable::<T>::new();
                table.push(1.5);
                table.push(1.25);
                let e: Extrapolation<T> = table.push(1.125);
                // Allowance: epsilon step exact on a geometric sequence; 4 eps for 3 roundings.
                assert!((e.value - 1.0).abs() <= 4.0 * T::EPSILON);
            }
            #[test]
            fn example_gauss_legendre_orders() {
                for &n in GAUSS_LEGENDRE_ORDERS.iter() {
                    let v = gauss_legendre(|x: T| x, 0.0, 2.0, n).unwrap();
                    // Allowance: rule replay k eps resabs with k = 16, resabs = 2.
                    assert!((v - 2.0).abs() <= 16.0 * T::EPSILON * 2.0, "{n}");
                }
            }
            #[test]
            fn example_gauss_legendre() {
                let v = gauss_legendre(|x: T| x * x, 0.0, 1.0, 2).unwrap();
                // Allowance: rule replay k eps resabs with k = 16, resabs = 1/3.
                assert!((v - 1.0 / 3.0).abs() <= 16.0 * T::EPSILON);
            }
            #[test]
            fn example_pair() {
                assert_eq!(Pair::Gk21.kronrod_points(), 21);
                assert_eq!(Pair::Gk21.gauss_points(), 10);
                let e = gauss_kronrod(|x: T| x, 0.0, 1.0, Pair::Gk15).unwrap();
                assert_eq!(e.evaluations, Pair::Gk15.kronrod_points());
            }
            #[test]
            fn example_rule_estimate() {
                let e: RuleEstimate<T> = gauss_kronrod(|x: T| x, -1.0, 1.0, Pair::Gk21).unwrap();
                assert!(e.resabs >= e.result.abs());
            }
            #[test]
            fn example_gauss_kronrod() {
                let e = gauss_kronrod(|x: T| x * x, 0.0, 1.0, Pair::Gk21).unwrap();
                // Allowance: rule replay k eps resabs with k = 16, resabs = 1/3.
                assert!((e.result - 1.0 / 3.0).abs() <= 16.0 * T::EPSILON);
            }
            #[test]
            fn example_qag() {
                let o = Options::<T>::default();
                let mut w = Workspace::<T, 50>::new();
                let r = qag(|x: T| x.cos(), 0.0, 1.0, Pair::Gk31, &o, &mut w);
                near(r.unwrap().value, (T::ONE).sin(), &o);
            }
            #[test]
            fn example_qagi() {
                let o = Options::<T>::default();
                let mut w = Workspace::<T, 50>::new();
                let r = qagi(
                    |x| 1.0 / (1.0 + x * x),
                    -T::INFINITY,
                    T::INFINITY,
                    &o,
                    &mut w,
                );
                near(r.unwrap().value, T::from_f64(core::f64::consts::PI), &o);
            }
            #[test]
            fn example_qags() {
                let o = Options::<T>::default();
                let mut w = Workspace::<T, 50>::new();
                let r = qags(|x: T| 1.0 / x.sqrt(), 0.0, 1.0, &o, &mut w);
                near(r.unwrap().value, 2.0, &o);
            }
            #[test]
            fn example_qagp() {
                let o = Options::<T>::default();
                let mut w = Workspace::<T, 50>::new();
                let r =
                    ricemath_quad::qags::qagp(|x: T| (x - 0.5).abs(), 0.0, 1.0, &[0.5], &o, &mut w);
                near(r.unwrap().value, 0.25, &o);
            }
            #[test]
            fn example_romberg() {
                let o = Options::<T>::default();
                near(
                    romberg(|x| x * x, 0.0, 1.0, &o).unwrap().value,
                    1.0 / 3.0,
                    &o,
                );
            }
            #[test]
            fn example_simpson() {
                assert_eq!(simpson(&[T::ZERO, 1.0, 4.0], 3.0).unwrap(), 8.0);
            }
            #[test]
            fn example_trapezoid() {
                assert_eq!(trapezoid(&[T::ZERO, 1.0, 2.0], 0.5).unwrap(), 1.0);
            }
            #[test]
            fn example_trapezoid_x() {
                assert_eq!(
                    trapezoid_x(&[T::ZERO, 1.0, 3.0], &[1.0, 1.0, 1.0]).unwrap(),
                    3.0
                );
            }
            #[test]
            fn example_sinh_sinh() {
                let o = Options::<T>::default();
                let r = sinh_sinh(|x: T| 1.0 / (1.0 + x * x), &o).unwrap();
                near(r.value, T::from_f64(core::f64::consts::PI), &o);
            }
            #[test]
            fn example_tanh_sinh() {
                let o = Options::<T>::default();
                near(
                    tanh_sinh(|x: T| 1.0 / x.sqrt(), 0.0, 1.0, &o)
                        .unwrap()
                        .value,
                    2.0,
                    &o,
                );
            }
            #[test]
            fn example_gauss_legendre_batch() {
                let mut out = [Ok(T::ZERO)];
                let f = |_: usize, xs: &[T], vs: &mut [T]| vs.copy_from_slice(xs);
                gauss_legendre_batch(f, &[0.0], &[2.0], 2, &mut out).unwrap();
                assert_eq!(out[0], Ok(2.0));
            }
            #[test]
            fn example_trapezoid_batch() {
                let mut out = [Ok(T::ZERO)];
                trapezoid_batch(&[0.0, 2.0], 1, &[1.0], &mut out).unwrap();
                assert_eq!(out[0], Ok(1.0));
            }
            #[test]
            fn example_simpson_batch() {
                let mut out = [Ok(T::ZERO)];
                simpson_batch(&[0.0, 1.0, 4.0], 1, &[1.0], &mut out).unwrap();
                assert_eq!(out[0], Ok(simpson(&[T::ZERO, 1.0, 4.0], 1.0).unwrap()));
            }
            #[test]
            fn example_batch_kernel() {
                assert!(!batch_kernel().is_empty());
            }
            #[test]
            fn example_batch_error() {
                let mut out = [Ok(T::ZERO)];
                let e: BatchError =
                    trapezoid_batch(&[0.0, 1.0, 2.0], 2, &[1.0, 1.0], &mut out).unwrap_err();
                assert!(matches!(e, BatchError::SampleLayout { .. }));
            }
            #[test]
            fn example_batch_chunk() {
                let lanes = BATCH_CHUNK + 1;
                let mut out = vec![Ok(T::ZERO); lanes];
                let y = vec![T::ONE; 2 * lanes];
                trapezoid_batch(&y, lanes, &vec![T::ONE; lanes], &mut out).unwrap();
                assert!(out.iter().all(|r| *r == Ok(1.0)));
            }
            #[test]
            fn example_version() {
                assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
                assert_eq!(<T as Float>::from_f64(1.0), 1.0);
            }
        }
    };
}
item_examples!(item_examples_f64, f64);
item_examples!(item_examples_f32, f32);

#[test]
fn one_example_per_public_item_and_precision() {
    // Given each public item, when listing the example macro, then each has one named example.
    let source = include_str!("doc_examples.rs");
    let body = source.split("macro_rules! item_examples").nth(1).unwrap();
    let lib = include_str!("../src/lib.rs");
    let batch = include_str!("../src/batch.rs");
    let lib = format!("{lib}{}", include_str!("../src/qags.rs"));
    for item in PUBLIC_ITEMS {
        let screaming = !item.chars().any(char::is_lowercase);
        let mut snake = String::new();
        for (i, c) in item.chars().enumerate() {
            if c.is_uppercase() && i > 0 && !screaming {
                snake.push('_');
            }
            snake.push(c.to_ascii_lowercase());
        }
        assert!(body.contains(&format!("fn example_{snake}()")), "{item}");
        assert!(
            lib.contains(item) || batch.contains(item),
            "{item} not public"
        );
    }
    for ty in ["f64", "f32"] {
        assert!(source.contains(&format!("item_examples!(item_examples_{ty}, {ty});")));
    }
}

#[test]
fn task_inventory_has_forms_or_specific_reasons() {
    // Given the source-checkout inventory, when checked, then each task function has a form or a reason.
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms/sampled.tsv"),
    )
    .unwrap();
    for (name, expected) in [
        ("trapezoid", "yes"),
        ("simpson", "yes"),
        ("cumulative_trapezoid", "-"),
        ("weights_between", "-"),
        ("integral_u_with_common", "-"),
    ] {
        let row = text
            .lines()
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap();
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields[3], expected, "{name}");
        if expected == "-" {
            assert!(fields[8].contains("uncertain:"), "{name}");
            assert!(!fields[8].contains("to do"), "{name}");
        }
    }
}
