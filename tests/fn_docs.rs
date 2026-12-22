//! Given/When/Then regression checks for the public-function documentation lint.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: &str) -> Option<Output> {
    let child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; checker = runpy.run_path(sys.argv[1]); faults = checker['check_source']('src/sample.rs', sys.stdin.read()); print(*faults, sep=chr(10)); sys.exit(bool(faults))",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return None;
        }
    };
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.stderr.is_empty(), "{output:?}");
    Some(output)
}

const DOCS: &str = "/// # Usage\n/// Call it.\n/// # Examples\n/// An example.\n/// # See also\n/// A related item.\n";

#[test]
fn missing_sections_report_file_line_and_each_heading() {
    // Given a public function without docs, when checked, then every section is reported.
    let Some(output) = check("pub fn missing() {}\n") else {
        return;
    };
    assert!(!output.status.success());
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("src/sample.rs:1"));
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(diagnostic.contains(heading), "{diagnostic}");
        let Some(output) = check(&format!(
            "{}pub fn partial() {{}}",
            DOCS.replace(heading, "Other")
        )) else {
            return;
        };
        assert!(!output.status.success());
    }
}

#[test]
fn result_requires_errors_across_lines_and_attributes() {
    // Given a multiline Result signature, when checked, then Errors is required.
    let signature = "#[must_use]\npub\nfn fallible<T>(\n value: T,\n) -> core::result::Result<T, ()> { Ok(value) }";
    let Some(output) = check(&format!("{DOCS}{signature}")) else {
        return;
    };
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("# Errors")
    );
    let Some(output) = check(&format!("{DOCS}/// # Errors\n/// On failure.\n{signature}")) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn comments_strings_and_restricted_functions_are_ignored() {
    // Given text resembling declarations, when checked, then only public items count.
    let Some(output) = check(
        r####"
// pub fn comment() -> Result<(), ()> {}
/* nested /* pub fn hidden() {} */ pub fn hidden_too() {} */
const TEXT: &str = r###"pub fn raw_string() {}"###;
const OTHER: &str = "pub fn string() {}";
fn private() {}
pub(crate) fn internal() {}
pub(super) fn parent() {}
"####,
    ) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn example_headings_and_neighbor_docs_do_not_satisfy_sections() {
    // Given headings inside a code fence or on a neighbor, then missing docs still fail.
    let Some(output) = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn fenced() {}\n",
    ) else {
        return;
    };
    assert!(!output.status.success());
    let Some(output) = check(&format!(
        "{DOCS}fn private() {{}}\npub fn undocumented() {{}}"
    )) else {
        return;
    };
    assert!(!output.status.success());
}

#[test]
fn complete_non_result_docs_pass_without_errors_section() {
    // Given complete docs and Result only in the body, when checked, then the item passes.
    let Some(output) = check(&format!(
        "{DOCS}#[must_use]\npub const fn valid() {{ let _: Result<(), ()> = Ok(()); }}"
    )) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn crate_passes_documentation_check() {
    // Given the crate sources, when the CLI runs, then all public functions pass.
    let output = Command::new("python3")
        .args([
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py"),
        ])
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(output.status.success(), "{output:?}");
}
