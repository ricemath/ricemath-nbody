//! Builds and runs `capi/tests/uncertain.c` and `uncertain_cpp.cpp` against the static library.
use std::path::PathBuf;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c_and_cpp_tests_pass() {
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    let r = root();
    let lib = r.join("target/release/libricemath_nbody_capi.a");
    if !lib.exists() {
        return; // the gate builds the release library first
    }
    let out = r.join("target/capi");
    std::fs::create_dir_all(&out).unwrap();
    for (cc, std, src, exe) in [
        ("cc", "-std=c99", "uncertain.c", "uncertain-rs"),
        ("c++", "-std=c++11", "uncertain_cpp.cpp", "uncertain-cpp-rs"),
    ] {
        let exe = out.join(exe);
        let built = Command::new(cc)
            .args([std, "-Wall", "-Wextra", "-Werror", "-I"])
            .arg(r.join("capi/include"))
            .arg("-I")
            .arg(r.join("capi/tests"))
            .arg(r.join("capi/tests").join(src))
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .status()
            .unwrap();
        assert!(built.success(), "{src} does not compile");
        let ran = Command::new(&exe)
            .arg(r.join("tests/data/uncertain_reference.tsv"))
            .status()
            .unwrap();
        assert!(ran.success(), "{src} fails");
    }
}
