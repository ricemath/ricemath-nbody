//! Offline gate test: the release workflows install what they call, define each `$LIB_` name,
//! and the CPAN tag check passes for the right tags only.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Check = Result<(), Box<dyn core::error::Error>>;

fn workflow_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here (unpacked crate); check skipped");
        None
    }
}

fn read(name: &str) -> Result<Option<String>, std::io::Error> {
    match workflow_dir() {
        Some(dir) => fs::read_to_string(dir.join(name)).map(Some),
        None => Ok(None),
    }
}

const FILES: [&str; 6] = [
    "cpan.yml",
    "maven.yml",
    "release.yml",
    "npm.yml",
    "wheels.yml",
    "nuget.yml",
];

/// The jobs of a workflow as (name, text): a job key has two spaces of indent.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut missing = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("LIB_") {
        let tail = &rest[at..];
        let len = tail
            .find(|c: char| !(c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit()))
            .unwrap_or(tail.len());
        let name = &tail[..len];
        let defined = text
            .lines()
            .any(|l| l.trim().starts_with(&format!("{name}:")));
        if !defined && !missing.contains(&name.to_string()) {
            missing.push(name.to_string());
        }
        rest = &tail[len..];
    }
    missing
}

#[test]
fn every_lib_name_is_defined() -> Check {
    for file in FILES {
        if let Some(text) = read(file)? {
            let missing = undefined_lib_names(&text);
            assert!(missing.is_empty(), "{file}: undefined names {missing:?}");
        }
    }
    Ok(())
}

#[test]
fn undefined_lib_name_is_named() {
    let missing = undefined_lib_names("env:\n  LIB_A: 1\nrun: echo $LIB_A $LIB_B\n");
    assert_eq!(missing, vec!["LIB_B".to_string()]);
}

#[test]
fn jobs_install_what_they_call() -> Check {
    for file in FILES {
        let Some(text) = read(file)? else {
            return Ok(());
        };
        for (job, body) in jobs(&text) {
            if let Some(at) = body.find("cpanm --notest") {
                let before = &body[..at];
                assert!(
                    before.contains("install -y cpanminus")
                        && before.contains("PERL5LIB=")
                        && before.contains("GITHUB_ENV"),
                    "{file}: job {job} calls cpanm without an install step and PERL5LIB"
                );
            }
            if let Some(at) = body.find("-m pytest") {
                assert!(
                    body[..at].contains("install") && body[..at].contains("pytest"),
                    "{file}: job {job} runs pytest without install"
                );
            }
            let uses_java = ["javac ", "java --", "mvn "]
                .iter()
                .filter_map(|w| body.find(w))
                .min();
            if let Some(at) = uses_java {
                assert!(
                    body[..at].contains("actions/setup-java@"),
                    "{file}: job {job} uses java without setup-java"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn maven_uses_only_the_setup_java_home() -> Check {
    if let Some(text) = read("maven.yml")? {
        assert!(
            !text.contains("JAVA_HOME_"),
            "maven.yml still searches for a named JDK"
        );
    }
    Ok(())
}

/// The `run:` text of the step that compares the tag with the tarball.
fn tag_step(text: &str) -> String {
    let start = text
        .find("      - name: Verify the tag version")
        .expect("step present");
    let tail = &text[start..];
    let run = tail.find("        run: |\n").expect("run text") + "        run: |\n".len();
    let body = &tail[run..];
    let end = body.find("        id: version").unwrap_or(body.len());
    body[..end]
        .lines()
        .map(|l| l.strip_prefix("          ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_tag(script: &str, tag: &str) -> Result<bool, Box<dyn core::error::Error>> {
    let tmp = std::env::temp_dir().join(format!("cpan-tag-{}-{tag}", std::process::id()));
    fs::create_dir_all(tmp.join("dist"))?;
    fs::write(tmp.join("dist/Math-RiceMath-Nbody-0.2.0.tar.gz"), "")?;
    let out = tmp.join("out");
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&tmp)
        .env("REF_NAME", tag)
        .env("GITHUB_OUTPUT", &out)
        .status()?;
    fs::remove_dir_all(&tmp)?;
    Ok(status.success())
}

#[test]
fn cpan_tag_check_accepts_matching_tags_only() -> Check {
    let Some(text) = read("cpan.yml")? else {
        return Ok(());
    };
    let script = tag_step(&text);
    assert!(run_tag(&script, "v0.2.0")?, "v0.2.0 must pass");
    assert!(run_tag(&script, "perl-v0.2.0")?, "perl-v0.2.0 must pass");
    assert!(!run_tag(&script, "v0.2.1")?, "v0.2.1 must fail");
    Ok(())
}
