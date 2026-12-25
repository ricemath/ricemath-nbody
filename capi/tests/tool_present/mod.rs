/// True when `program` starts. In the gate a missing program is an error, not a skip.
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        // Write to stderr directly: libtest captures eprintln! output of passing tests.
        let _ = std::io::Write::write_all(
            &mut std::io::stderr(),
            format!("SKIP: {program} is not installed\n").as_bytes(),
        );
    }
    starts
}
