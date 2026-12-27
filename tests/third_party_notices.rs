//! NOTICE carries the licence texts of the compiled crates; each package copies it.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn notice_is_current_with_the_compiled_crates() {
    let out = Command::new("python3")
        .current_dir(root())
        .args(["-I", "tools/third_party_notices.py", "--check"])
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn notice_has_the_licence_text_of_libm_as_mit_only() {
    let notice = read("NOTICE");
    assert!(notice.contains("5. libm (Rust crate), the only dependency, MIT"));
    assert!(!notice.contains("libm (Rust crate), the only dependency, MIT OR Apache-2.0"));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
}

#[test]
fn go_copy_of_notice_equals_the_root_file() {
    assert_eq!(read("NOTICE"), read("go/NOTICE"));
}

#[test]
fn npm_package_and_c_archive_carry_notice() {
    let build = read("wasm/build-npm.sh");
    assert!(build.contains("LICENSE-MIT LICENSE-APACHE NOTICE"));
    let package = read("wasm/js/package.json");
    assert!(package.contains("\"NOTICE\""));
    let c = read(".github/workflows/c-release.yml");
    assert!(c.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE"));
}

#[test]
fn python_wheel_names_the_licence_files() {
    let pyproject = read("python/pyproject.toml");
    assert!(pyproject
        .contains("license-files = [\"licenses/LICENSE-MIT\", \"licenses/LICENSE-APACHE\", \"licenses/NOTICE\"]"));
    let ignore = read(".gitignore");
    assert!(ignore.lines().any(|l| l == "/python/licenses/"));
    let gate = read("tools/gate.sh");
    assert!(gate.contains("third_party_notices.py --check"));
    assert!(gate.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/licenses/"));
    let wheels = read(".github/workflows/wheels.yml");
    assert!(wheels.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/licenses/"));
}
