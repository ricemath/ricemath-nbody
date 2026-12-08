//! README.md is the crate page: it starts with the library and holds only text for users.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given README.md, when read, then the crate name and a description come first.
#[test]
fn starts_with_the_crate_name_and_a_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-nbody"));
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or_default();
    assert!(description.starts_with("This crate calculates "));
}

// Given README.md, when read, then install, example and licence follow in this order.
#[test]
fn has_the_user_sections_in_order() {
    let found = ["## Install", "## Example", "## Citations and licence"].map(line_of);
    assert!(found.iter().all(Option::is_some), "missing heading");
    assert!(found.is_sorted(), "wrong heading order");
    assert!(README.contains("cargo add ricemath-nbody"));
    if let Some(other) = line_of("## Other languages") {
        assert!(Some(other) > line_of("## Example"));
    }
}

// Given README.md, when searched, then it has no text about the work on the repository.
#[test]
fn has_no_repository_work_text() {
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
        assert!(!README.contains(banned), "README.md has {banned:?}");
    }
}

// Given the language folders, when README.md is read, then each has a header, status and link.
#[test]
fn describes_each_other_language() {
    let section = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(section, _)| section);
    let expected = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let parts: Vec<&str> = section.split("\n### ").skip(1).collect();
    assert_eq!(parts.len(), expected.len());
    for (part, (name, document)) in parts.iter().zip(expected) {
        assert_eq!(part.lines().next(), Some(name));
        assert!(
            part.contains("Status: complete, not yet published.")
                || part.contains("Status: partial."),
            "{name} needs a status"
        );
        assert!(
            part.contains(&format!("]({document})")),
            "{name} needs its link"
        );
    }
}
