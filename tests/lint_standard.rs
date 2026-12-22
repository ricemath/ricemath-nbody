//! Given/When/Then regression checks for lint standard v1.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn exceptions(attribute: &str) -> Option<(usize, String)> {
    let child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; checker = runpy.run_path(sys.argv[1]); faults = []; count = checker['rust_exceptions']('src/sample.rs', sys.stdin.read(), faults); print(count); print(*faults, sep=chr(10))",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_lints.py"))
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
    // Construct the attribute so the checker's source scan does not count test data.
    write!(child.stdin.take().unwrap(), "#{attribute}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let (count, faults) = text.split_once('\n').unwrap();
    Some((count.parse().unwrap(), faults.trim().to_owned()))
}

fn checker(args: &[&str]) -> Option<Output> {
    Command::new("python3")
        .args([
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_lints.py"),
        ])
        .args(args)
        .output()
        .map_err(|error| eprintln!("SKIP: python3 cannot start: {error}"))
        .ok()
}

#[test]
fn each_nested_expect_requires_its_own_reason() {
    // Given two nested expects, when only the second has a reason, then the first fails R3.
    let Some((_, faults)) = exceptions(
        "[cfg_attr(test, expect(dead_code), expect(unused_imports, reason = \"explained\"))]",
    ) else {
        return;
    };
    assert!(faults.contains("src/sample.rs: an expect( attribute without reason"));
}

#[test]
fn nested_expect_counts_only_lint_names() {
    // Given two justified expects, when counted, then each lint name counts once for R4.
    let Some((count, faults)) = exceptions(
        "[cfg_attr(test, expect(dead_code, reason = \"first (reason)\"), expect(unused_imports, unused_variables, reason = \"second\"))]",
    ) else {
        return;
    };
    assert!(faults.is_empty(), "{faults}");
    assert_eq!(count, 3);
}

#[test]
fn nested_allow_is_rejected() {
    // Given an allow in cfg_attr, when checked, then R3 reports the forbidden attribute.
    let Some((_, faults)) = exceptions("[cfg_attr(test, allow(dead_code))]") else {
        return;
    };
    assert!(faults.contains("src/sample.rs: an allow( lint attribute"));
}

#[test]
fn repository_and_forbidden_mutation_self_test_pass() {
    // Given this repository, when R1-R6 run, then configuration, baseline and mutations pass.
    for args in [&[][..], &["--self-test"][..]] {
        let Some(output) = checker(args) else { return };
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with("lint standard v1: ok,")
        );
    }
}
