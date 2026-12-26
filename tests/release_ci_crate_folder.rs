//! Offline gate test: the crate-folder lines of release-ci.yml copy the number crate
//! into the one unpacked crate folder, and never create a folder whose name holds a star.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type Check = Result<(), Box<dyn core::error::Error>>;

const WORKFLOW: &str = ".github/workflows/release-ci.yml";
const TEMPLATE: &str = "docs/sources/ci-template/release-ci.yml";

fn read(rel: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
}

/// The crate name from the `LIB_CRATE:` line of the workflow.
fn lib_crate(text: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.trim().strip_prefix("LIB_CRATE:"))
        .map(|value| value.trim().to_string())
}

/// Each block between the `crate-folder:begin` and `crate-folder:end` markers, as script lines.
fn blocks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "# crate-folder:begin" {
            current = Some(String::new());
        } else if trimmed == "# crate-folder:end" {
            if let Some(block) = current.take() {
                out.push(block);
            }
        } else if let Some(block) = current.as_mut() {
            block.push_str(trimmed);
            block.push('\n');
        }
    }
    out
}

fn scratch(tag: &str) -> Result<PathBuf, std::io::Error> {
    let dir = std::env::temp_dir().join(format!("nbody-crate-folder-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Makes the package folder with `count` unpacked crate folders, each holding a Cargo.toml.
fn make_package(pkg: &Path, lib: &str, count: usize) -> Result<(), std::io::Error> {
    fs::create_dir_all(pkg)?;
    for index in 0..count {
        let crate_dir = pkg.join(format!("{lib}-0.1.{index}"));
        fs::create_dir_all(&crate_dir)?;
        fs::write(crate_dir.join("Cargo.toml"), "[package]\nname = \"x\"\n")?;
    }
    Ok(())
}

/// The workspace holds the core copy that the block copies in.
fn make_workspace(ws: &Path) -> Result<(), std::io::Error> {
    let core = ws.join("vendor/generated/num-core");
    fs::create_dir_all(core.join("src"))?;
    fs::write(
        core.join("Cargo.toml"),
        "[package]\nname = \"ricemath-core\"\n",
    )?;
    Ok(())
}

fn run_block(block: &str, pkg: &Path, ws: &Path, lib: &str) -> Result<Output, std::io::Error> {
    Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(block)
        .env("pkg_dir", pkg)
        .env("LIB_CRATE", lib)
        .current_dir(ws)
        .output()
}

fn star_names(pkg: &Path) -> Result<Vec<String>, std::io::Error> {
    let mut names = Vec::new();
    for entry in fs::read_dir(pkg)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.contains('*') {
            names.push(name);
        }
    }
    Ok(names)
}

#[test]
fn given_three_jobs_when_the_block_runs_then_core_lands_in_the_one_crate_folder() -> Check {
    for rel in [WORKFLOW, TEMPLATE] {
        let text = read(rel)?;
        let lib = lib_crate(&text).ok_or("LIB_CRATE is missing")?;
        let found = blocks(&text);
        assert_eq!(found.len(), 3, "{rel}: one block for each job");
        for (index, block) in found.iter().enumerate() {
            let root = scratch(&format!("ok-{index}"))?;
            let (pkg, ws) = (root.join("unpacked"), root.join("ws"));
            make_package(&pkg, &lib, 1)?;
            make_workspace(&ws)?;
            let out = run_block(block, &pkg, &ws, &lib)?;
            assert!(out.status.success(), "{rel} block {index}: {out:?}");
            let copied = pkg.join(format!("{lib}-0.1.0/vendor/generated/num-core/Cargo.toml"));
            assert!(copied.is_file(), "{rel} block {index}: core not copied");
            assert!(
                star_names(&pkg)?.is_empty(),
                "{rel} block {index}: star folder"
            );
            let _ = fs::remove_dir_all(&root);
        }
    }
    Ok(())
}

#[test]
fn given_no_or_two_crate_folders_when_the_block_runs_then_it_fails_without_a_star_folder() -> Check
{
    let text = read(WORKFLOW)?;
    let lib = lib_crate(&text).ok_or("LIB_CRATE is missing")?;
    for (case, count) in [("none", 0_usize), ("two", 2)] {
        for (index, block) in blocks(&text).iter().enumerate() {
            let root = scratch(&format!("{case}-{index}"))?;
            let (pkg, ws) = (root.join("unpacked"), root.join("ws"));
            make_package(&pkg, &lib, count)?;
            make_workspace(&ws)?;
            let out = run_block(block, &pkg, &ws, &lib)?;
            assert!(
                !out.status.success(),
                "{case} folders, block {index}: must fail"
            );
            assert!(
                star_names(&pkg)?.is_empty(),
                "{case} folders, block {index}: star folder"
            );
            let _ = fs::remove_dir_all(&root);
        }
    }
    Ok(())
}
