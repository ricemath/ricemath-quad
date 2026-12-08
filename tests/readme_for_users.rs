//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when read, then the first line is the crate name and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-quad"));
    let intro: Vec<_> = lines
        .skip_while(|line| line.trim().is_empty())
        .take_while(|line| !line.trim().is_empty())
        .collect();
    assert!(!intro.is_empty());
    assert!(!intro[0].starts_with('#'));
    assert!(intro.join(" ").contains("integra"));
}

#[test]
fn readme_sections_in_user_order() {
    // Given the README, when its headings are found, then Install, Example and Citations are in order.
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-quad"));
    let add = README.find("cargo add ricemath-quad").unwrap();
    assert!(install < add && add < example);
    if let Some(other) = heading_position("## Other languages") {
        assert!(example < other);
    }
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searched, then no factory, branch, count or publish-state text is in it.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_other_languages_have_status_and_link() {
    // Given the Other languages section, when read, then each language has a header, a status and a link.
    let start = heading_position("## Other languages").expect("## Other languages");
    let section = &README[start..];
    let section = section[3..]
        .find("\n## ")
        .map_or(section, |end| &section[..end + 3]);
    let mut last = 0;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
    ] {
        let at = section
            .lines()
            .scan(0, |offset, line| {
                let here = *offset;
                *offset += line.len() + 1;
                Some((here, line))
            })
            .find(|(_, line)| *line == header)
            .map(|(here, _)| here)
            .unwrap_or_else(|| panic!("{header}"));
        assert!(at >= last, "{header} out of order");
        last = at;
        let body = &section[at + header.len()..];
        let body = body.find("\n### ").map_or(body, |end| &body[..end]);
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header}: status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header}: link"
        );
        assert!(body.contains("The repository of this crate also contains"));
    }
}
