//! Offline contract check: each job of release-ci.yml tests the unpacked crate package.

use core::error::Error;
use std::fs;
use std::path::Path;

type Check = Result<(), Box<dyn Error>>;

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml"),
    )
}

/// The text of one job: from its name line to the next job name line.
fn job<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let (_, tail) = text.split_once(&format!("\n  {name}:\n"))?;
    let end = tail.find("\n  emulated:\n").filter(|_| name != "emulated");
    let end = if name == "native" {
        tail.find("\n  musl:\n")
    } else {
        end
    };
    Some(end.map_or(tail, |at| tail.get(..at).unwrap_or(tail)))
}

#[test]
fn given_release_ci_when_read_then_each_job_tests_the_unpacked_package() -> Check {
    let text = workflow()?;
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name).ok_or("job is missing")?;
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            body.contains("\"$LIB_CRATE\"-*"),
            "{name}: the crate name is not LIB_CRATE"
        );
    }
    let native = job(&text, "native").ok_or("native job is missing")?;
    assert!(native.contains("cargo test --release --config"));
    assert!(native.contains("patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\""));
    let emulated = job(&text, "emulated").ok_or("emulated job is missing")?;
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }})"));
    assert!(emulated.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
    Ok(())
}

#[test]
fn given_release_ci_when_read_then_native_and_alpine_check_for_one_crate_file() -> Check {
    let text = workflow()?;
    for name in ["native", "musl"] {
        let body = job(&text, name).ok_or("job is missing")?;
        assert!(body.contains("expected exactly one .crate file"), "{name}");
    }
    let native = job(&text, "native").ok_or("native job is missing")?;
    assert!(native.contains("\"${#crates[@]}\" -ne 1"));
    Ok(())
}

#[test]
fn given_release_ci_when_read_then_the_windows_path_goes_through_cygpath() -> Check {
    let text = workflow()?;
    let native = job(&text, "native").ok_or("native job is missing")?;
    assert!(native.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
    Ok(())
}
