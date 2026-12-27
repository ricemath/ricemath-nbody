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

/// The text of each job, starting with its header line `name:` (two spaces of indent).
fn jobs(text: &str) -> Vec<&str> {
    text.split("\n  ")
        .filter(|part| {
            let head = part.lines().next().unwrap_or("");
            head.ends_with(':') && !head.contains(' ') && !head.is_empty()
        })
        .collect()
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
                _ => out.push(format!("{name}: a step runs maturin build without {STAGE} before it")),
            }
            match step[build..].find(CHECK) {
                Some(_) => {}
                None => out.push(format!("{name}: a step runs maturin build without {CHECK} after it")),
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
        .map(|job| job.split("\n      - ").filter(|s| s.contains(BUILD)).count())
        .sum::<usize>();
    assert_eq!(steps, 3, "Linux image, macOS and Windows, free-threaded");
}

/// Given a copy of the workflow without the staging call, when it is checked, then the copy is refused.
#[test]
fn given_copy_without_stage_call_when_checked_then_refused() {
    let text = read(WORKFLOW).replace(&format!("bash {STAGE}"), "true");
    assert!(!refusals(&text).is_empty());
}

/// Given a copy of the workflow whose wheel jobs never call the check, when it is checked, then it is refused.
#[test]
fn given_copy_without_check_call_when_checked_then_refused() {
    let text = read(WORKFLOW).replace(CHECK, "true");
    assert!(!refusals(&text).is_empty());
}

/// Given a copy where only the free-threaded check is changed, when it is checked, then it is refused.
#[test]
fn given_copy_with_changed_freethreaded_check_when_checked_then_refused() {
    let text = read(WORKFLOW);
    let line = "python -I tools/python/check_wheel_licences.py wheelhouse\n";
    assert_eq!(text.matches(line).count(), 2, "Linux image and free-threaded lines");
    let last = text.rfind(line).unwrap();
    let mut changed = text.clone();
    changed.replace_range(last..last + line.len(), "echo skipped\n");
    assert!(!refusals(&changed).is_empty());
}
