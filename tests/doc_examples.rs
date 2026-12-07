//! Runnable README and guide examples and checks for the documentation and metadata contracts.

#[test]
fn readme_block_1() {
    use ricemath_quad::{Options, Workspace, qags};
    let options = Options::<f64>::default();
    let mut workspace = Workspace::<f64, 50>::new();
    let integral = qags(|x| x * x, 0.0, 1.0, &options, &mut workspace).unwrap();
    assert!(integral.is_converged());
    assert!((integral.value - 1.0 / 3.0).abs() <= integral.abserr);
    assert!(integral.abserr <= options.tolerance(integral.value));
    assert!(integral.evaluations <= options.max_evaluations);
    assert!(integral.steps > 0);
    assert_eq!(integral.status.ier(), 0);
}

#[test]
fn readme_sections_and_root_function_index() {
    // Given the public root exports, when reading the README, then every function has a row.
    let readme = include_str!("../README.md");
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Factory progress",
            "## What you can compute",
            "## Install and integrate a function",
            "## Find an integration function",
            "## Handle errors and choose inputs",
            "## Check accuracy and validation",
            "## Batch API and SIMD",
            "## Use other languages",
            "## Citations and licence",
        ]
    );
    for line in include_str!("../src/lib.rs").lines() {
        if let Some(export) = line.strip_prefix("pub use ") {
            let names = export.rsplit_once("::").unwrap().1;
            for name in names
                .trim_matches(['{', '}', ';'])
                .split(',')
                .map(str::trim)
            {
                if name.chars().next().is_some_and(char::is_lowercase) {
                    let prefix = format!("| `{name}` |");
                    let row = readme.lines().find(|row| row.starts_with(&prefix)).unwrap();
                    assert_eq!(row.split('|').count(), 6, "{name}: four columns required");
                }
            }
        }
    }
    assert!(readme.contains("| `EpsilonTable::push` |"));
    assert!(readme.contains("integrand units"));
    assert!(readme.contains("coordinate units"));
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given each Rust block, when compared with its test, then their bodies are identical.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        count += 1;
        let code = block.split_once("```").unwrap().0;
        let signature = format!("fn readme_block_{}() {{\n", index + 1);
        let body = tests
            .split_once(&signature)
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        let normalize = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(normalize(code), normalize(body));
    }
    assert_eq!(count, 1);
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
    assert!(readme.contains("(docs/guide/index.md)"));
    let tasks = readme
        .split("## What you can compute")
        .nth(1)
        .unwrap()
        .split("## Install")
        .next()
        .unwrap();
    for link in tasks.split("](docs/guide/").skip(1) {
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
    // Given public docs, when checked, then precision and qagp units are explicit.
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
    let qagp = include_str!("../src/qags.rs")
        .split("pub fn qags<")
        .nth(1)
        .unwrap()
        .split("pub fn qagp<")
        .next()
        .unwrap();
    for required in [
        "coordinate units",
        "integrand units",
        "caller type",
        "spec/qagp.yaml",
    ] {
        assert!(qagp.contains(required), "qagp docs: {required}");
    }
    for (name, docs) in [
        ("gauss", include_str!("../src/gauss.rs")),
        ("kronrod", include_str!("../src/kronrod.rs")),
        ("sampled", include_str!("../src/sampled.rs")),
    ] {
        assert!(
            docs.contains("caller type"),
            "{name}: arithmetic convention"
        );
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
