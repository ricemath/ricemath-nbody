//! Tests of `tools/bibliography.py` on small sample trees, and of the register of this repository.
//!
//! Each test builds a sample tree under the target folder, runs the check and reads its output.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const MODULES: [&str; 15] = [
    "batch/kernel",
    "composition",
    "encounter",
    "gravity",
    "gravity_tiled",
    "hybrid",
    "invariants",
    "jacobi",
    "leapfrog",
    "stages",
    "timescales",
    "tree",
    "uncertain",
    "units",
    "vector",
];

const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"Roe, A.\"]\ntitle = \"A title\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCTIONS: &str =
    "[\"add\"]\nkind = \"definition\"\nmethod = \"docs/methods/vector.md#add\"\n";
const VECTOR: &str = "/// Adds.\npub fn add() {}\n";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn put(root: &Path, rel: &str, text: &str) -> TestResult {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)?;
    Ok(())
}

/// A sample with one public function `add`, one work, one method section and no gaps.
fn sample(name: &str) -> Result<PathBuf, Box<dyn Error>> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib-{name}"));
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    for module in MODULES {
        put(&root, &format!("src/{module}.rs"), "")?;
    }
    put(&root, "src/vector.rs", VECTOR)?;
    put(&root, "docs/bibliography/works.toml", WORKS)?;
    put(&root, "docs/bibliography/functions.toml", FUNCTIONS)?;
    put(&root, "docs/bibliography/first-gaps.txt", "")?;
    put(&root, "docs/missing-citations.txt", "")?;
    put(
        &root,
        "docs/methods/vector.md",
        "# Notes\n\n## add\nAdds.\n",
    )?;
    run(&root, "--write")?;
    Ok(root)
}

fn run(root: &Path, mode: &str) -> Result<(bool, String), Box<dyn Error>> {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg(mode)
        .arg("--root")
        .arg(root)
        .output()?;
    Ok((out.status.success(), String::from_utf8(out.stdout)?))
}

/// Changes the sample, then returns the output of a failed check.
fn fails_with(root: &Path, rel: &str, text: &str) -> Result<String, Box<dyn Error>> {
    put(root, rel, text)?;
    let (ok, out) = run(root, "--check")?;
    assert!(!ok, "check passed but must fail: {out}");
    Ok(out)
}

#[test]
fn sample_passes() -> TestResult {
    let root = sample("pass")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(ok, "{out}");
    Ok(())
}

/// Given a new public function with no entry, when the check runs, then it fails and names it.
#[test]
fn new_function_without_entry_fails() -> TestResult {
    let root = sample("noentry")?;
    let out = fails_with(
        &root,
        "src/vector.rs",
        &format!("{VECTOR}pub fn extra() {{}}\n"),
    )?;
    assert!(out.contains("extra: public function has no entry"), "{out}");
    Ok(())
}

/// Given a function whose only ref is read none, when it is not in the gap list, then the check fails.
#[test]
fn incomplete_function_must_be_in_gap_list() -> TestResult {
    let root = sample("incomplete")?;
    let entry = "[\"add\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/vector.md#add\"\nrefs = [{ work = \"w1\", locator = \"missing\", read = \"none\", role = \"algorithm\" }]\n";
    let out = fails_with(&root, "docs/bibliography/functions.toml", entry)?;
    assert!(
        out.contains("add: not complete; add it to missing-citations.txt"),
        "{out}"
    );
    Ok(())
}

/// Given a gap name that is not in first-gaps.txt, when the check runs, then it fails.
#[test]
fn gap_name_outside_first_gaps_fails() -> TestResult {
    let root = sample("firstgaps")?;
    let entry = "[\"add\"]\nkind = \"algorithm\"\nmethod = \"docs/methods/vector.md#add\"\n";
    put(&root, "docs/bibliography/functions.toml", entry)?;
    let out = fails_with(
        &root,
        "docs/missing-citations.txt",
        "add\tno source was read\n",
    )?;
    assert!(
        out.contains("add: gap name is not in first-gaps.txt"),
        "{out}"
    );
    put(&root, "docs/bibliography/first-gaps.txt", "add\n")?;
    run(&root, "--write")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(ok, "{out}");
    Ok(())
}

#[test]
fn complete_function_in_gap_list_fails() -> TestResult {
    let root = sample("completegap")?;
    put(&root, "docs/bibliography/first-gaps.txt", "add\n")?;
    let out = fails_with(&root, "docs/missing-citations.txt", "add\tno reason\n")?;
    assert!(
        out.contains("add: function is complete; remove it"),
        "{out}"
    );
    Ok(())
}

#[test]
fn name_missing_in_src_fails() -> TestResult {
    let root = sample("nosrc")?;
    let entry = format!(
        "{FUNCTIONS}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/vector.md#add\"\n"
    );
    let out = fails_with(&root, "docs/bibliography/functions.toml", &entry)?;
    assert!(out.contains("ghost: name does not exist in src/"), "{out}");
    Ok(())
}

#[test]
fn ref_without_work_via_heading_or_locator_fails() -> TestResult {
    let root = sample("refs")?;
    let head = "[\"add\"]\nkind = \"published\"\nmethod = \"docs/methods/vector.md#add\"\n";
    let cases = [
        (
            "refs = [{ work = \"nope\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]\n",
            "ref names no work",
        ),
        (
            "refs = [{ work = \"w1\", locator = \"p. 1\", read = \"via\", role = \"formula\" }]\n",
            "read via needs `via`",
        ),
        (
            "refs = [{ work = \"w1\", locator = \"missing\", read = \"direct\", role = \"formula\" }]\n",
            "needs a locator",
        ),
    ];
    for (refs, text) in cases {
        let out = fails_with(
            &root,
            "docs/bibliography/functions.toml",
            &format!("{head}{refs}"),
        )?;
        assert!(out.contains(text), "{out}");
    }
    let entry = "[\"add\"]\nkind = \"definition\"\nmethod = \"docs/methods/vector.md#absent\"\n";
    let out = fails_with(&root, "docs/bibliography/functions.toml", entry)?;
    assert!(out.contains("heading absent is missing"), "{out}");
    Ok(())
}

#[test]
fn made_file_is_written_and_not_compared() -> TestResult {
    // works.bib is not in git: --check writes it over a hand edit and does not fail.
    let root = sample("differs")?;
    put(&root, "docs/bibliography/works.bib", "hand edit\n")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(ok, "{out}");
    let text = fs::read_to_string(root.join("docs/bibliography/works.bib"))?;
    assert!(!text.contains("hand edit"), "{text}");
    Ok(())
}

#[test]
fn spec_read_may_not_say_more_than_the_register() -> TestResult {
    let root = sample("spec")?;
    let spec =
        "name: s\n  - source: \"A\"\n    work: w1\n    locator: \"p. 1\"\n    read: direct\n";
    let out = fails_with(&root, "spec/s.yaml", spec)?;
    assert!(out.contains("says more than the register"), "{out}");
    Ok(())
}

/// Given the functions of this repository, when the check runs, then it passes.
#[test]
fn repository_register_is_consistent() -> TestResult {
    // The register is joined from its parts; a fresh clone has not joined them yet.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let joined = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(root)
        .output()?;
    assert!(joined.status.success());
    let (ok, out) = run(root, "--check")?;
    assert!(ok, "{out}");
    Ok(())
}
