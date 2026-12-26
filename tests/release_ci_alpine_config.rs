//! Offline gate test: the "Test in Alpine" job of release-ci.yml passes each `--config` value
//! to cargo with double quotes. The script sits between single quotes of `sh -eu -c '...'`, so
//! a single quote inside the script would be removed by the outer shell.
#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

type Check = Result<(), Box<dyn core::error::Error>>;

const WORKFLOW: &str = ".github/workflows/release-ci.yml";
const EXPECTED: &str = "patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"";

fn read(rel: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
}

/// The text of the Alpine job from its step name up to the next job, as lines.
fn alpine_job(text: &str) -> Option<&str> {
    let start = text.find("- name: Test in Alpine")?;
    let rest = &text[start..];
    let end = rest.find("\n  emulated:").unwrap_or(rest.len());
    Some(&rest[..end])
}

/// The script of the job: the text after `sh -eu -c '` up to the line that is only `'`.
fn alpine_script(job: &str) -> Option<&str> {
    let open = "sh -eu -c '";
    let start = job.find(open)? + open.len();
    let rest = &job[start..];
    let end = rest
        .find("\n            '\n")
        .or_else(|| rest.find("\n'"))?;
    Some(&rest[..end])
}

/// Each `--config` value of the script, as the raw shell word that follows the option.
fn config_words(script: &str) -> Vec<&str> {
    script
        .split("--config ")
        .skip(1)
        .filter_map(|after| after.split(|c: char| c.is_whitespace() || c == ')').next())
        .collect()
}

/// Runs the word through `sh` as the job does, and returns what cargo would receive.
fn shell_value(word: &str) -> Result<String, Box<dyn core::error::Error>> {
    let out = Command::new("sh")
        .arg("-c")
        .arg(format!("printf '%s' {word}"))
        .output()?;
    if !out.status.success() {
        return Err("sh failed on a --config word".into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

/// The workflow is a repository file: the unpacked package has no `.github/`, so the test
/// returns early there. The gate runs it on the repository, where the workflow exists.
fn workflow_text() -> Result<Option<String>, std::io::Error> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WORKFLOW);
    if !path.exists() {
        return Ok(None);
    }
    fs::read_to_string(path).map(Some)
}

#[test]
fn alpine_script_has_no_single_quote() -> Check {
    let Some(text) = workflow_text()? else {
        return Ok(());
    };
    let job = alpine_job(&text).ok_or("no Test in Alpine job")?;
    let script = alpine_script(job).ok_or("no sh -eu -c script in the Alpine job")?;
    if script.contains('\'') {
        return Err("the Alpine script holds a single quote".into());
    }
    Ok(())
}

#[test]
fn alpine_config_values_reach_cargo_quoted() -> Check {
    let Some(text) = workflow_text()? else {
        return Ok(());
    };
    let job = alpine_job(&text).ok_or("no Test in Alpine job")?;
    let script = alpine_script(job).ok_or("no sh -eu -c script in the Alpine job")?;
    let words = config_words(script);
    if words.len() < 2 {
        return Err(format!("expected at least 2 --config uses, found {}", words.len()).into());
    }
    for word in words {
        let value = shell_value(word)?;
        if value != EXPECTED {
            return Err(format!("cargo gets {value:?} for {word}, not {EXPECTED:?}").into());
        }
    }
    Ok(())
}
