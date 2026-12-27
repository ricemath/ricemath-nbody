//! Offline contract check that each release platform runs the complete C API test package.

use std::fs;
use std::path::Path;

type Check = Result<(), Box<dyn core::error::Error>>;

const WORKFLOW: &str = ".github/workflows/release-ci.yml";
const OLD_SELECTIVE_COMMAND: &str = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test hybrid --test mutants_1_ov --test mutants_2_ov --test replay --test replay_later --test threads --test yoshida6";

fn read_repo(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

fn job<'a>(workflow: &'a str, name: &str) -> Option<&'a str> {
    let (_, tail) = workflow.split_once(&format!("\n  {name}:\n"))?;
    let end = tail
        .lines()
        .scan(0, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("    "))
        .map_or(tail.len(), |(offset, _)| offset);
    tail.get(..end)
}

fn has_full_test_command(body: &str, runner: &str) -> bool {
    body.lines().any(|line| {
        let line = line.trim();
        line.starts_with(runner)
            && line.contains("--release --locked -p \"$LIB_CAPI_PACKAGE\"")
            && !line.contains(" --test ")
    })
}

fn capi_test_files() -> std::io::Result<Vec<String>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/tests");
    let entries = fs::read_dir(dir)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<std::io::Result<Vec<_>>>()?;
    let mut names = entries
        .into_iter()
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"))
        })
        .collect::<Vec<_>>();
    names.sort();
    Ok(names)
}

#[test]
fn given_release_ci_when_test_files_change_then_each_platform_runs_the_package_suite() -> Check {
    let workflow = read_repo(WORKFLOW)?;
    let files = capi_test_files()?;
    assert!(!files.is_empty(), "capi/tests has no Rust test files");
    for (name, runner) in [
        ("native", "cargo test"),
        ("musl", "cargo test"),
        ("emulated", "cross test"),
    ] {
        let body = job(&workflow, name).ok_or_else(|| format!("missing {name} job"))?;
        assert!(
            has_full_test_command(body, runner),
            "{name} does not run all C API tests"
        );
    }
    let emulated = job(&workflow, "emulated").ok_or("missing emulated job")?;
    for (file, test, reason) in [
        (
            "pages_examples.rs",
            "every_c_example_prints_its_text_block",
            "directly runs native C executables",
        ),
        (
            "uncertain_c.rs",
            "c_and_cpp_tests",
            "directly runs native C and C++ executables",
        ),
    ] {
        assert!(
            files.iter().any(|name| name == file),
            "unknown exception file {file}"
        );
        assert!(emulated.contains(file), "missing exception for {file}");
        assert!(emulated.contains(reason), "missing reason for {file}");
        assert!(
            emulated.contains(&format!("--skip {test}")),
            "{test} is not skipped by name"
        );
    }
    Ok(())
}

#[test]
fn given_the_old_selective_workflow_when_checked_then_unlisted_files_fail_coverage() -> Check {
    let workflow = read_repo(WORKFLOW)?;
    let old = workflow.replace(
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --config 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'",
        OLD_SELECTIVE_COMMAND,
    );
    let native = job(&old, "native").ok_or("missing native job")?;
    assert!(!has_full_test_command(native, "cargo test"));
    assert!(!OLD_SELECTIVE_COMMAND.contains("--test pages_examples"));
    assert!(!OLD_SELECTIVE_COMMAND.contains("--test uncertain_c"));
    Ok(())
}
