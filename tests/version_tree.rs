//! Every manifest, citation file and lock entry of this repository states the crate version.

use std::fs;
use std::path::Path;

/// The text of a repository file, or `None` when the packaged crate does not hold it.
fn read(path: &str) -> Option<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).ok()
}

#[test]
fn manifests_and_citation_state_the_crate_version() {
    // Given the head, when each manifest and CITATION.cff is read, then each states the version.
    let quoted = format!("version = \"{}\"", ricemath_nbody::VERSION);
    for path in [
        "Cargo.toml",
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
        "python/pyproject.toml",
    ] {
        if let Some(text) = read(path) {
            assert!(text.lines().any(|line| line == quoted), "{path}");
        }
    }
    if let Some(text) = read("CITATION.cff") {
        let cited = format!("version: {}", ricemath_nbody::VERSION);
        assert!(text.lines().any(|line| line == cited), "CITATION.cff");
    }
}

#[test]
fn lock_entries_of_own_packages_state_the_crate_version() {
    // Given the head, when each Cargo.lock is read, then own package entries state the version.
    let quoted = format!("version = \"{}\"", ricemath_nbody::VERSION);
    for path in ["Cargo.lock", "python/pyo3/Cargo.lock"] {
        let Some(text) = read(path) else { continue };
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line.starts_with("name = \"ricemath-nbody") {
                assert_eq!(lines.next(), Some(quoted.as_str()), "{path}: {line}");
            }
        }
    }
}
