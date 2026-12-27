//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name, so it finds the library where it is installed.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_nbody_capi.so";

/// Finds the shared library that the gate builds (target/release, or target/debug).
fn built_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("target"));
    for profile in ["release", "debug"] {
        let lib = target.join(profile).join(SHORT_NAME);
        if lib.is_file() {
            return lib;
        }
    }
    panic!(
        "{SHORT_NAME} is missing under {}; build it with cargo build -p ricemath-nbody-capi",
        target.display()
    );
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().expect("run tool");
    assert!(
        out.status.success(),
        "{:?} failed: {}",
        cmd,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The NEEDED entries of an ELF file, as `readelf -d` prints them.
fn needed(path: &Path) -> Vec<String> {
    let text = run(Command::new("readelf").arg("-d").arg(path));
    text.lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_soname_short_name() {
    let lib = built_library();
    let text = run(Command::new("readelf").arg("-d").arg(&lib));
    let soname = text
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1)?.split(']').next())
        .unwrap_or("");
    assert_eq!(soname, SHORT_NAME, "readelf -d output:\n{text}");
}

#[test]
fn program_linked_with_full_path_needs_only_short_name() {
    let lib = built_library();
    let dir = std::env::temp_dir().join(format!("soname-linux-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp folder");
    let src = dir.join("main.c");
    fs::write(
        &src,
        "#include \"ricemath_nbody.h\"\n\
         #include <stddef.h>\n\
         int main(void) { return rm_nbody_version() == NULL; }\n",
    )
    .expect("write source");
    let exe = dir.join("prog");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    run(Command::new("cc")
        .arg("-std=c99")
        .arg("-I")
        .arg(&include)
        .arg(&src)
        .arg(&lib)
        .arg("-lm")
        .arg("-ldl")
        .arg("-lpthread")
        .arg("-o")
        .arg(&exe));
    let names = needed(&exe);
    assert!(
        names.iter().any(|n| n == SHORT_NAME),
        "NEEDED is {names:?}, expected {SHORT_NAME}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED holds a path: {names:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}
