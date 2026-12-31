//! Given/When/Then check for the scoped review gate (`tools/gate_scope.py`).

use std::path::Path;
use std::process::Command;

#[test]
fn given_gate_scope_when_self_test_runs_then_it_exits_zero() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(output) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        println!("skipped: python3 is not installed");
        return;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "gate_scope self-test failed: {text}"
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output: {text}"
    );
}
