//! Given docs/c-api.md, every `c` block followed by a `text` block must print that text,
//! and every function of the header must have its own section.
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");
const HEADER: &str = include_str!("../include/ricemath_nbody.h");

fn blocks(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for part in text.split("```c\n").skip(1) {
        let Some((code, rest)) = part.split_once("```\n\n```text\n") else {
            continue;
        };
        if code.contains("```") {
            continue;
        }
        let Some((expected, _)) = rest.split_once("```") else {
            continue;
        };
        found.push((code.to_string(), expected.to_string()));
    }
    found
}

fn run_example(dir: &Path, root: &Path, index: usize, code: &str) -> Result<String, String> {
    let source = dir.join(format!("example{index}.c"));
    let program = dir.join(format!("example{index}"));
    std::fs::write(&source, code).map_err(|e| e.to_string())?;
    let lib = root.join("target/release/libricemath_nbody_capi.a");
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&source)
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&program)
        .output()
        .map_err(|e| e.to_string())?;
    if !build.status.success() {
        return Err(String::from_utf8_lossy(&build.stderr).into_owned());
    }
    let run = Command::new(&program).output().map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&run.stdout).into_owned())
}

#[cfg(all(unix, not(target_env = "musl")))]
// Given each c example of docs/c-api.md, when it is built and run, then it prints the block after it.
#[test]
fn every_c_example_prints_its_text_block() -> Result<(), String> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-nbody-capi",
        ])
        .current_dir(&root)
        .status()
        .map_err(|e| e.to_string())?;
    assert!(built.success(), "release build of the C library failed");
    let all = blocks(PAGE);
    assert!(
        all.len() >= 40,
        "the page needs the example of each function"
    );
    let dir = std::env::temp_dir().join(format!("capi-pages-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut bad = Vec::new();
    for (index, (code, expected)) in all.iter().enumerate() {
        let got = run_example(&dir, &root, index, code)?;
        if got.trim_end() != expected.trim_end() {
            bad.push(format!(
                "example {index}:\n{code}\nexpected:\n{expected}\ngot:\n{got}"
            ));
        }
    }
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    Ok(())
}

// Given the header, when docs/c-api.md is read, then each function has its own section with every part.
#[test]
fn every_header_function_has_a_section() {
    let body = PAGE.split("\n## Technical notes").next().unwrap_or("");
    let mut count = 0;
    for line in HEADER.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_nbody_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap_or("");
        let second_form = ["_f32", "_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix).is_some_and(|plain| {
                let declaration = format!("int32_t rm_nbody_{plain}(");
                HEADER.contains(&declaration)
                    || include_str!("../include/ricemath_nbody_x13.h").contains(&declaration)
            })
        });
        if second_form || name.starts_with("error_kind") {
            continue;
        }
        count += 1;
        let marker = format!("\n### `{name}`\n");
        let start = body.find(&marker);
        assert!(start.is_some(), "no section for {name}");
        let section = body.get(start.unwrap_or(0) + 5..).unwrap_or("");
        let section = section.split("\n### ").next().unwrap_or("");
        for part in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            assert!(
                section.contains(&format!("- **{part}:**")),
                "{name}: missing {part}"
            );
        }
        assert!(
            section.contains("| Name | Type | Unit | Meaning | Limits |"),
            "{name}: no inputs table"
        );
    }
    assert!(count >= 40);
}
