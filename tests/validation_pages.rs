#![doc = "Checks that validation pages agree with specs, fixtures and measured results."]
mod common;
#[path = "common/oscillatory.rs"]
mod osc;

use core::fmt::Write as _;
use std::{collections::BTreeMap, fs, path::PathBuf};

use ricemath_quad::{EpsilonTable, Float, simpson, trapezoid, trapezoid_x};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

// The specs use single-line scalars; this deliberately does not parse general YAML.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.trim()
        .trim_start_matches("- ")
        .strip_prefix(key)
        .map(|s| s.trim().trim_matches('"'))
}

fn scalar<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|l| field(l, key))
        .unwrap_or_else(|| panic!("missing {key}"))
}

fn specs() -> Vec<(String, String)> {
    let mut specs: Vec<_> = fs::read_dir(root().join("spec"))
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "yaml"))
        .map(|p| fs::read_to_string(p).unwrap())
        // The functions of the module `cubature` have no page in docs/validation yet;
        // The cubature work may not change that folder. Their routes are in spec/ and
        // docs/expansion/cubature-rs.md; a later row adds the pages and removes this filter.
        // The 13 functions of the sampled-data-with-uncertainty module have no page in
        // docs/validation yet: the pages read the fixture tables of docs/validation-report.json,
        // and this row may not change tests/fixtures/. Their routes are in spec/ and
        // docs/expansion/sampled-data-with-uncertainty-rs.md; the reference values are
        // tests/data/sampled_cases.tsv, replayed by tests/sampled_data.rs.
        .filter(|text| scalar(text, "row:") != "QUAD-SAMPLED-DATA-WITH-UNCERTAINTY-RS")
        // The module `principal_value` is in the same state: its routes are in spec/ and in
        // docs/expansion/cauchy-principal-value.md.
        .filter(|text| !["cubature", "principal_value"].contains(&scalar(text, "module:")))
        .map(|text| (scalar(&text, "name:").to_owned(), text))
        .collect();
    specs.sort();
    assert!(!specs.is_empty(), "no specs");
    specs
}

fn page(name: &str) -> String {
    read(&format!("docs/validation/{name}.md"))
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    text.split_once(&format!("## {heading}\n"))
        .unwrap_or_else(|| panic!("missing {heading}"))
        .1
        .split("\n## ")
        .next()
        .unwrap()
        .trim()
}

fn citations(spec: &str) -> Vec<String> {
    let block = spec
        .split_once("citations:\n")
        .unwrap()
        .1
        .split("validation:")
        .next()
        .unwrap();
    let mut bullets = Vec::<String>::new();
    for line in block.lines() {
        if let Some(source) = field(line, "source:") {
            bullets.push(format!("- {source}"));
        } else {
            for key in ["locator:", "read:", "via:"] {
                if let Some(value) = field(line, key) {
                    write!(bullets.last_mut().unwrap(), "; {key} {value}").unwrap();
                }
            }
        }
    }
    bullets
}

#[test]
fn every_spec_has_a_page() {
    for (name, spec) in specs() {
        let text = page(&name);
        assert_eq!(
            text.lines().next(),
            Some(format!("# {name}").as_str()),
            "{name}"
        );
        assert!(
            text.lines()
                .any(|l| l == format!("Signature: {}", scalar(&spec, "signature:"))),
            "{name}: signature"
        );
        for key in ["summary:", "method:"] {
            assert!(text.contains(scalar(&spec, key)), "{name}: {key}");
        }
        let headings: Vec<_> = text.lines().filter(|l| l.starts_with("## ")).collect();
        assert_eq!(
            headings,
            [
                "## Sources",
                "## Validation routes",
                "## Fixture rows",
                "## Limits"
            ],
            "{name}"
        );
        let limits = spec
            .lines()
            .find_map(|l| field(l, "known_limits:"))
            .unwrap_or("None stated in the spec.");
        assert_eq!(section(&text, "Limits"), limits, "{name}: limits");
    }
}

#[test]
fn sources_match_specs() {
    for (name, spec) in specs() {
        assert_eq!(
            section(&page(&name), "Sources"),
            citations(&spec).join("\n"),
            "{name}: sources"
        );
    }
}

#[test]
fn routes_match_specs() {
    for (name, spec) in specs() {
        let mut expected = Vec::new();
        let mut route = "";
        for line in spec.lines() {
            if let Some(r) = field(line, "route:") {
                route = r;
            }
            if let Some(what) = field(line, "what:") {
                expected.push(format!("- Route {route}: {what}"));
            }
            if let Some(test) = field(line, "test:") {
                expected.push(format!("  Test: {test}"));
            }
        }
        let text = page(&name);
        assert_eq!(
            section(&text, "Validation routes"),
            expected.join("\n"),
            "{name}: routes"
        );
        assert_eq!(
            text.lines().filter(|l| l.starts_with("- Route ")).count(),
            expected.len() / 2,
            "{name}: extra route"
        );
    }
}

#[derive(Debug)]
struct Entry {
    name: String,
    kind: String,
    rows: usize,
    ratio: Option<String>,
}

fn report() -> Vec<Entry> {
    read("docs/validation-report.json")
        .split('{')
        .skip(1)
        .map(|object| {
            let fields: BTreeMap<_, _> = object
                .split('}')
                .next()
                .unwrap()
                .split(',')
                .map(|f| {
                    let (k, v) = f.split_once(':').expect("report field");
                    (k.trim().trim_matches('"'), v.trim().trim_matches('"'))
                })
                .collect();
            Entry {
                name: fields["name"].to_owned(),
                kind: fields["type"].to_owned(),
                rows: fields["rows"].parse().unwrap(),
                ratio: fields.get("max_o_ratio").map(|s| (*s).to_owned()),
            }
        })
        .collect()
}

fn belongs(name: &str, entry: &str) -> bool {
    match name {
        "gauss_legendre" => entry.starts_with("gl"),
        "gauss_kronrod" => entry.starts_with("gk"),
        "epsilon_table" => entry == "sequences",
        // The uncertainty forms return the plain value bit for bit. Their pages use the
        // same fixture measurements; independent analytic tests check propagation.
        "trapezoid_u" => entry == "trapezoid",
        "simpson_u" => entry == "simpson",
        _ => name == entry,
    }
}

/// The four oscillating-integral rules are not in the report example: their fixture rows are
/// replayed here (tests/fixtures/oscillatory.tsv) and the table is checked against that.
fn osc_entry(name: &str) -> Option<Entry> {
    if !(name.starts_with("ooura_") || name.starts_with("filon_")) {
        return None;
    }
    let cases = osc::cases(name);
    for c in &cases {
        assert!(c.converged, "{name} {}", c.label);
    }
    let worst = cases.iter().map(osc::Case::ratio).fold(0.0, f64::max);
    Some(Entry {
        name: name.to_owned(),
        kind: "f64".to_owned(),
        rows: cases.len(),
        ratio: Some(format!("{worst:.3e}")),
    })
}

fn table(name: &str) -> Vec<Entry> {
    let text = page(name);
    let mut lines = section(&text, "Fixture rows").lines();
    assert_eq!(
        lines.next(),
        Some("| entry | type | rows | largest error / tol |"),
        "{name}: table header"
    );
    assert_eq!(
        lines.next(),
        Some("| --- | --- | --- | --- |"),
        "{name}: table separator"
    );
    let entries: Vec<_> = lines
        .map(|line| {
            let fields: Vec<_> = line.split('|').map(str::trim).collect();
            assert_eq!(fields.len(), 6, "{name}: table line {line}");
            assert!(
                fields[0].is_empty() && fields[5].is_empty(),
                "{name}: {line}"
            );
            Entry {
                name: fields[1].to_owned(),
                kind: fields[2].to_owned(),
                rows: fields[3]
                    .parse()
                    .unwrap_or_else(|e| panic!("{name}: {}: {e}", fields[1])),
                ratio: Some(fields[4].to_owned()),
            }
        })
        .collect();
    let keys = |es: &[Entry]| {
        let mut keys: Vec<_> = es
            .iter()
            .map(|e| (e.name.clone(), e.kind.clone()))
            .collect();
        keys.sort();
        keys
    };
    if let Some(own) = osc_entry(name) {
        assert_eq!(keys(&entries), keys(&[own]), "{name}: table entries");
        return entries;
    }
    let expected: Vec<_> = report()
        .into_iter()
        .filter(|e| belongs(name, &e.name))
        .collect();
    assert!(!expected.is_empty(), "{name}: no report entries");
    assert_eq!(keys(&entries), keys(&expected), "{name}: table entries");
    entries
}

fn fixture_count(entry: &Entry) -> usize {
    if let Some(own) = osc_entry(&entry.name) {
        return own.rows;
    }
    let base = if entry.name.starts_with("gl") || entry.name.starts_with("gk") {
        "rules"
    } else if entry.name == "sequences" {
        "sequences"
    } else if ["trapezoid", "trapezoid_x", "simpson"].contains(&entry.name.as_str()) {
        "samples"
    } else {
        "cases"
    };
    let suffix = match entry.kind.as_str() {
        "f32" => "_f32",
        "f64" => "",
        other => panic!("unknown type {other}"),
    };
    let path = if entry.name == "qagp" {
        format!("tests/data/qagp{suffix}.tsv")
    } else {
        format!("tests/fixtures/{base}{suffix}.tsv")
    };
    read(&path)
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .skip(1)
        .filter(|l| base == "sequences" || l.split('\t').next() == Some(&entry.name))
        .count()
}

#[test]
fn row_counts_match_fixtures() {
    let report = report();
    for (name, _) in specs() {
        for e in table(&name) {
            let at = format!("docs/validation/{name}.md: {} {}", e.name, e.kind);
            assert_eq!(e.rows, fixture_count(&e), "{at}: fixture count");
            if let Some(own) = osc_entry(&e.name) {
                assert_eq!(e.ratio, own.ratio, "{at}: largest error / tol");
                continue;
            }
            let r = report
                .iter()
                .find(|r| r.name == e.name && r.kind == e.kind)
                .unwrap();
            assert_eq!(e.rows, r.rows, "{at}: report count");
        }
    }
}

fn measured<T: Float>() -> BTreeMap<String, String> {
    let mut ratios = BTreeMap::<String, f64>::new();
    for s in common::replay::read_samples::<T>() {
        let value = match s.rule.as_str() {
            "trapezoid" => trapezoid(&s.y, s.dx.unwrap()),
            "trapezoid_x" => trapezoid_x(&s.x, &s.y),
            "simpson" => simpson(&s.y, s.dx.unwrap()),
            other => panic!("unknown sample rule {other}"),
        }
        .unwrap()
        .to_f64();
        let ratio = (value - s.o).abs() / s.tol;
        assert!(ratio.is_finite(), "{} {}: nonfinite ratio", s.rule, s.id);
        let max = ratios.entry(s.rule).or_default();
        *max = max.max(ratio);
    }
    let mut max = 0.0_f64;
    for s in common::replay::read_sequences::<T>() {
        let mut table = EpsilonTable::<T>::new();
        let value = s
            .terms
            .into_iter()
            .map(|v| table.push(v).value)
            .last()
            .expect("sequence terms");
        let ratio = (value.to_f64() - s.o).abs() / s.tol;
        assert!(ratio.is_finite(), "{}: nonfinite ratio", s.id);
        max = max.max(ratio);
    }
    ratios.insert("sequences".to_owned(), max);
    ratios
        .into_iter()
        .map(|(k, v)| (k, format!("{v:.3e}")))
        .collect()
}

#[test]
fn largest_errors_match() {
    let f64_ratios = measured::<f64>();
    let f32_ratios = measured::<f32>();
    println!("f64: {f64_ratios:?}\nf32: {f32_ratios:?}");
    let report = report();
    for (name, _) in specs() {
        for e in table(&name) {
            if osc_entry(&e.name).is_some() {
                continue;
            }
            let r = report
                .iter()
                .find(|r| r.name == e.name && r.kind == e.kind)
                .unwrap();
            let measured = if e.kind == "f64" {
                &f64_ratios
            } else {
                &f32_ratios
            };
            let expected = r.ratio.as_ref().unwrap_or_else(|| &measured[&e.name]);
            assert_eq!(
                e.ratio.as_ref().unwrap(),
                expected,
                "docs/validation/{name}.md: {} {}: largest error / tol",
                e.name,
                e.kind
            );
        }
    }
}

#[test]
fn no_page_without_spec() {
    let mut expected: Vec<_> = specs()
        .into_iter()
        .map(|(name, _)| format!("{name}.md"))
        .collect();
    let mut actual: Vec<_> = fs::read_dir(root().join("docs/validation"))
        .expect("docs/validation missing")
        .map(|p| {
            let p = p.unwrap();
            assert!(
                p.file_type().unwrap().is_file(),
                "unexpected directory: {:?}",
                p.path()
            );
            p.file_name().into_string().unwrap()
        })
        .collect();
    expected.sort();
    actual.sort();
    assert_eq!(actual, expected, "docs/validation: page set");
}
