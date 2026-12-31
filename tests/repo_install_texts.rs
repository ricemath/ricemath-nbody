//! Verify `tools/check_install_texts.py` passes on the repo and fails on a page
//! with `"The package is not on NuGet yet"`.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn install_texts_check_passes_and_rejects_absence_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/check_install_texts.py");
    if !script.exists() {
        eprintln!("skipping: tools/check_install_texts.py absent in unpacked crate");
        return;
    }

    let ok = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .current_dir(root)
        .output()
        .expect("run check_install_texts.py");
    assert!(
        ok.status.success(),
        "check_install_texts.py failed:\n{}",
        String::from_utf8_lossy(&ok.stdout)
    );

    let tmp = std::env::temp_dir().join("nbody_install_text_test");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("create temp dir");
    fs::write(tmp.join("README.md"), "The package is not on NuGet yet.\n")
        .expect("write temp README.md");

    let bad = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg(&tmp)
        .output()
        .expect("run check_install_texts.py on temp dir");
    let _ = fs::remove_dir_all(&tmp);

    assert!(
        !bad.status.success(),
        "expected check to fail on NuGet absence text"
    );
    let out = String::from_utf8_lossy(&bad.stdout);
    assert!(
        out.contains("README.md"),
        "expected output to name README.md, got: {out}"
    );
}
