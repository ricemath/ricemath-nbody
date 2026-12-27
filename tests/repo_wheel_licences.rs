//! Offline gate test: every step of `.github/workflows/wheels.yml` that runs `maturin build` first stages
//! the licence files with `tools/python/stage_licences.sh` and then checks its wheels with
//! `tools/python/check_wheel_licences.py` before the upload. The test also shows that a changed copy
//! of the workflow text is refused.
#![cfg(test)]

use std::fs;
use std::path::Path;

const WORKFLOW: &str = ".github/workflows/wheels.yml";
const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A job header: a line with exactly two spaces of indent, a lower-case name and a colon.
fn is_job_head(line: &str) -> bool {
    line.strip_prefix("  ")
        .filter(|rest| !rest.starts_with(' '))
        .and_then(|rest| rest.strip_suffix(':'))
        .is_some_and(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        })
}

/// The text of each job, starting with its header line.
fn jobs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if is_job_head(line) {
            out.extend(current.take());
            current = Some(format!("{line}\n"));
        } else if let Some(job) = current.as_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out.extend(current);
    out
}

/// Lists each step (a `- ` item at six spaces) that runs `maturin build` without the staging call
/// before it, or without the check call after it, in the same step.
fn refusals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for job in jobs(text) {
        let name = job.lines().next().unwrap_or("");
        for step in job.split("\n      - ") {
            let Some(build) = step.find(BUILD) else {
                continue;
            };
            match step.find(STAGE) {
                Some(stage) if stage < build => {}
                _ => out.push(format!(
                    "{name}: a step runs maturin build without {STAGE} before it"
                )),
            }
            match step[build..].find(CHECK) {
                Some(_) => {}
                None => out.push(format!(
                    "{name}: a step runs maturin build without {CHECK} after it"
                )),
            }
        }
    }
    out
}

/// Given the workflow file, when each step that runs `maturin build` is inspected, then the staging
/// call comes first and the check call comes after the build, in the same step, and three such steps exist.
#[test]
fn given_wheels_workflow_when_building_then_each_step_stages_and_checks_licences() {
    let text = read(WORKFLOW);
    assert_eq!(refusals(&text), Vec::<String>::new());
    let steps = jobs(&text)
        .iter()
        .map(|job| {
            job.split("\n      - ")
                .filter(|s| s.contains(BUILD))
                .count()
        })
        .sum::<usize>();
    assert_eq!(
        jobs(&text).len(),
        5,
        "on (the push trigger block), wheels, sdist, freethreaded, publish"
    );
    assert_eq!(steps, 3, "Linux image, macOS and Windows, free-threaded");
}

/// Given a copy of the workflow without the staging call, when it is checked, then the copy is refused.
#[test]
fn given_copy_without_stage_call_when_checked_then_refused() {
    let text = read(WORKFLOW).replace(&format!("bash {STAGE}"), "true");
    assert_ne!(refusals(&text), Vec::<String>::new());
}

/// Given a copy of the workflow whose wheel jobs never call the check, when it is checked, then it is refused.
#[test]
fn given_copy_without_check_call_when_checked_then_refused() {
    let text = read(WORKFLOW).replace(CHECK, "true");
    assert_ne!(refusals(&text), Vec::<String>::new());
}

/// Given a copy where only the free-threaded check is changed, when it is checked, then it is refused.
#[test]
fn given_copy_with_changed_freethreaded_check_when_checked_then_refused() {
    let text = read(WORKFLOW);
    assert_eq!(
        text.matches(CHECK).count(),
        3,
        "Linux image, macOS and Windows, free-threaded"
    );
    let last = text.rfind(CHECK).unwrap();
    let mut changed = text.clone();
    changed.replace_range(last..last + CHECK.len(), "tools/python/none.py");
    assert_ne!(refusals(&changed), Vec::<String>::new());
}
