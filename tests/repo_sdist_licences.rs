//! Offline gate test: the source package is built by `tools/python/build_sdist.sh`, with the three
//! licence copies present in python/; the archive carries each licence file once at its root, the copies
//! are back after the build, and no workflow job runs `maturin sdist` directly.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Check = Result<(), Box<dyn core::error::Error>>;

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Removes the copies that the test created in python/ when it goes out of scope.
struct Copies(Vec<PathBuf>);

impl Drop for Copies {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

fn scratch(tag: &str) -> Result<PathBuf, std::io::Error> {
    let dir = std::env::temp_dir().join(format!("sdist-licences-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// The entry names of a .tar.gz archive, read with the tar tool.
fn archive_entries(archive: &Path) -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let out = Command::new("tar").arg("-tzf").arg(archive).output()?;
    if !out.status.success() {
        return Err("tar could not list the source package".into());
    }
    Ok(String::from_utf8(out.stdout)?
        .lines()
        .map(str::to_string)
        .collect())
}

/// Given the three copies in python/, when the script builds the source package, then the script exits 0,
/// the archive has each licence file once at its root, and the copies are back in python/ afterwards.
#[test]
fn given_copies_in_python_when_script_runs_then_archive_has_each_licence_once_and_copies_return()
-> Check {
    let python = root().join("python");
    for name in LICENCES {
        if python.join(name).exists() {
            return Err(format!("python/{name} exists before the test; remove it first").into());
        }
    }
    let out_dir = scratch("build")?;
    let mut guard = Copies(Vec::new());
    for name in LICENCES {
        fs::copy(root().join(name), python.join(name))?;
        guard.0.push(python.join(name));
    }

    let status = Command::new("bash")
        .arg(root().join("tools/python/build_sdist.sh"))
        .arg(&out_dir)
        .current_dir(root())
        .status()?;
    if !status.success() {
        return Err(format!("build_sdist.sh exited with {status}").into());
    }

    for name in LICENCES {
        if !python.join(name).is_file() {
            return Err(format!("python/{name} is not back after the script").into());
        }
        if fs::read(python.join(name))? != fs::read(root().join(name))? {
            return Err(
                format!("python/{name} differs from the root file after the script").into(),
            );
        }
    }

    let archives: Vec<PathBuf> = fs::read_dir(&out_dir)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("pyrmathnbody-") && n.ends_with(".tar.gz"))
        })
        .collect();
    if archives.len() != 1 {
        return Err(format!("expected one source package, found {}", archives.len()).into());
    }
    let entries = archive_entries(&archives[0])?;
    for name in LICENCES {
        let count = entries
            .iter()
            .filter(|entry| {
                let mut parts = entry.splitn(2, '/');
                let _top = parts.next();
                parts.next() == Some(name)
            })
            .count();
        if count != 1 {
            return Err(
                format!("source package holds {name} {count} times at its root, not once").into(),
            );
        }
    }

    drop(guard);
    let _ = fs::remove_dir_all(&out_dir);
    Ok(())
}

/// Given the workflow files, when one of them runs `maturin sdist` on a line that is not a comment,
/// then the test fails; the sdist job must call `tools/python/build_sdist.sh`.
#[test]
fn given_workflow_files_when_read_then_no_job_runs_maturin_sdist_directly() -> Check {
    let dir = root().join(".github/workflows");
    let mut checked = 0usize;
    let mut calls_script = false;
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path)?;
        for (number, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') {
                continue;
            }
            if trimmed.contains("maturin sdist") {
                return Err(format!(
                    "{}:{} runs maturin sdist directly",
                    path.display(),
                    number + 1
                )
                .into());
            }
            if trimmed.contains("tools/python/build_sdist.sh") {
                calls_script = true;
            }
        }
    }
    if checked == 0 {
        return Err("no workflow files found".into());
    }
    if !calls_script {
        return Err("no workflow job calls tools/python/build_sdist.sh".into());
    }
    Ok(())
}
