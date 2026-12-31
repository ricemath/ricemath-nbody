//! Offline gate test: the Ada crate index fields and the Go module path have their final values.
//! The folders ada/ and go/ are not in the unpacked crate file; when a folder is absent the test
//! prints a message and passes, and when a folder is present a file in it must be present and exact.
#![cfg(test)]

use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the text of a file under the root, or None when its folder is not in this copy.
fn read_if_folder(folder: &str, file: &str) -> Option<Result<String, String>> {
    // The unpacked crate has no .git (the same guard as tests/parts.rs): it is not a full copy,
    // so the folders are not checked there even when the crate file carries part of one.
    if !root().join(".git").exists() {
        println!("skip: this is an unpacked crate, not a full copy of the repository");
        return None;
    }
    let dir = root().join(folder);
    if !dir.is_dir() {
        println!("skip: {folder}/ is not in this copy of the repository");
        return None;
    }
    Some(fs::read_to_string(dir.join(file)).map_err(|e| format!("{folder}/{file}: {e}")))
}

#[test]
fn ada_alire_authors_and_maintainers_are_exact() {
    let Some(text) = read_if_folder("ada", "alire.toml") else {
        return;
    };
    let text = text.expect("ada/alire.toml must be readable");
    assert!(
        text.lines().any(|l| l == r#"authors = ["Kevin J. Rice"]"#),
        "ada/alire.toml must have exactly: authors = [\"Kevin J. Rice\"]"
    );
    assert!(
        text.lines()
            .any(|l| l == r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "ada/alire.toml must have exactly: maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
    assert!(
        text.lines().any(|l| l == r#"name = "ricemath_nbody""#),
        "ada/alire.toml must keep name = \"ricemath_nbody\""
    );
}

#[test]
fn go_module_path_is_ricemath_nbody() {
    let Some(text) = read_if_folder("go", "go.mod") else {
        return;
    };
    let text = text.expect("go/go.mod must be readable");
    assert!(
        text.lines().any(|l| l == "module ricemath.com/nbody"),
        "go/go.mod must declare: module ricemath.com/nbody"
    );
}
