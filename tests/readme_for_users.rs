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
    assert!(description.starts_with("**Languages:** "));
    assert!(README.contains("`ricemath-nbody` is a library that works out"));
}

// Given README.md, when read, then install, example and licence follow in this order.
#[test]
fn has_the_user_sections_in_order() {
    let found = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ]
    .map(line_of);
    assert!(found.iter().all(Option::is_some), "missing heading");
    assert!(found.is_sorted(), "wrong heading order");
    assert!(README.contains("cargo add ricemath-nbody"));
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

// Given the public API, when the page is checked, then each function has a complete section.
#[test]
fn every_public_function_has_a_user_section() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for module in [
        "gravity",
        "invariants",
        "leapfrog",
        "composition",
        "jacobi",
        "encounter",
        "timescales",
        "vector",
        "stages",
    ] {
        let source = std::fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        for rest in source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
        {
            let name = rest.split('<').next().unwrap();
            let heading = format!("### {name}\n");
            let section = README
                .split_once(&heading)
                .unwrap_or_else(|| panic!("missing {name}"))
                .1
                .split("\n### ")
                .next()
                .unwrap();
            for label in [
                "In plain words",
                "Call",
                "Inputs",
                "Result",
                "Errors",
                "Example",
                "Method",
            ] {
                assert!(
                    section.contains(&format!("**{label}:**")),
                    "{name}: missing {label}"
                );
            }
            assert!(section.contains("| Name | Type | Unit | Meaning | Limits |"));
            let signature_start = format!("pub fn {}", rest.trim_end_matches(" {"));
            assert!(
                section.contains(&signature_start),
                "{name}: changed signature"
            );
            assert!(
                !section.contains("//!"),
                "{name}: source comments leaked into page"
            );
            assert!(README.contains(&format!("](#{name})")));
        }
    }
}

// Given the page, when its end is read, then dated releases, help and the licence are present.
#[test]
fn has_releases_help_and_footer() {
    for text in [
        "0.1.1",
        "0.1.0",
        "2026-12-08",
        "https://github.com/ricemath/ricemath-nbody/issues",
        "https://justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
    ] {
        assert!(README.contains(text), "missing {text}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}
