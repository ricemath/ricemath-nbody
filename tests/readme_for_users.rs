//! README.md is the crate page: it starts with the library and holds only text for users.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given README.md, when read, then the crate name, the Languages line and a description come first.
#[test]
fn starts_with_the_crate_name_and_a_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-nbody"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .unwrap_or_default()
            .starts_with("**Languages:**")
    );
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or_default();
    assert!(description.starts_with("`ricemath-nbody` is a library"));
}

// Given README.md, when read, then the sections follow the user order.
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
    assert!(line_of("## Other languages").is_none());
    assert!(README.contains("<!-- user-page -->"));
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
