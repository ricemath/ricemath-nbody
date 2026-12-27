//! Offline contract checks for the C archive release workflow.

use std::fs;
use std::path::Path;

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read_repo(path: &str) -> std::io::Result<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

fn job<'a>(workflow: &'a str, name: &str) -> Option<&'a str> {
    let marker = format!("\n  {name}:\n");
    let (_, tail) = workflow.split_once(&marker)?;
    let end = tail
        .lines()
        .scan(0, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| {
            line.starts_with("  ") && !line.starts_with("   ") && !line.trim().is_empty()
        })
        .map_or(tail.len(), |(offset, _)| offset);
    tail.get(..end)
}

fn pinned_actions(workflow: &str) -> bool {
    let mut count = 0;
    for line in workflow.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses: ") {
            count += 1;
            let Some((_, revision)) = action.split_once('@') else {
                return false;
            };
            let pin = revision.split_whitespace().next().unwrap_or_default();
            if pin.len() != 40 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count > 0
}

fn public_headers() -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    Ok(fs::read_dir(include)?
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("h"))
        })
        .collect())
}

fn has_all_public_headers(workflow: &str) -> bool {
    workflow.contains("cp capi/include/*.h \"$package/include/\"")
        && workflow.contains("public_headers=$(for header in capi/include/*.h; do printf '%s\\n'")
        && workflow.contains("sed -n 's|.*/include/||p' listing.txt | sed '/^$/d' | sort")
        && workflow.contains("[ \"$archive_headers\" = \"$public_headers\" ]")
}

fn has_build_targets(build: &str) -> bool {
    TARGETS.iter().all(|target| build.contains(target))
}

fn has_build_contract(build: &str) -> bool {
    [
        "fail-fast: false",
        "cargo build --offline --locked --release",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "${prefix}${LIB_CAPI_FILE}.${{ matrix.shared }}",
        "${prefix}${LIB_CAPI_FILE}.${{ matrix.static }}",
        "${LIB_CAPI_FILE}.dll.lib",
        "-std=c99 -Wall -Wextra -Werror -pedantic",
        "-std=c++11 -Wall -Wextra -Werror -pedantic",
        "LICENSE-MIT LICENSE-APACHE NOTICE",
        "actions/upload-artifact@",
        "if-no-files-found: error",
    ]
    .iter()
    .all(|required| build.contains(required))
}

fn guarded_release(workflow: &str) -> bool {
    let Some(release) = job(workflow, "release") else {
        return false;
    };
    let guards: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    guards == [RELEASE_GUARD]
        && release.lines().any(|line| line == "    needs: build")
        && !job(workflow, "build")
            .unwrap_or_default()
            .contains("gh release")
}

// Given the workflow, when checked offline, then tag triggers, pins, platforms and release checks exist.
#[test]
fn archive_workflow_contract() -> Result<(), Box<dyn core::error::Error>> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("    tags: ['v*', 'c-v*']"));
    assert!(workflow.lines().any(|line| line == "  workflow_dispatch:"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(pinned_actions(&workflow));
    assert!(guarded_release(&workflow));
    for required in [
        "LIB_CAPI_PACKAGE: ricemath-nbody-capi",
        "LIB_CAPI_FILE: ricemath_nbody_capi",
        "LIB_HEADER: ricemath_nbody.h",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    let build = job(&workflow, "build").ok_or("missing build")?;
    assert!(has_build_targets(build), "missing release target");
    assert!(has_build_contract(build));
    assert!(has_all_public_headers(&workflow));
    let unix = build
        .split_once("- name: Compile and link the staged Unix libraries")
        .ok_or("missing Unix compile step")?
        .1;
    assert!(unix.contains("-x c - -x none \"$PACKAGE/lib/$STATIC\""));
    assert!(unix.contains("-x c++ - -x none \"$PACKAGE/lib/$STATIC\""));
    assert!(unix.contains("for header in \"$PACKAGE\"/include/*.h; do"));
    assert!(unix.contains("-std=c99 -Wall -Wextra -Werror -pedantic"));
    assert!(unix.contains("-std=c++11 -Wall -Wextra -Werror -pedantic"));
    assert!(unix.contains("target/capi-headers.c"));
    assert!(unix.contains("target/capi-headers.cpp"));
    let release = job(&workflow, "release").ok_or("missing release")?;
    for required in [
        "contents: write",
        "actions/download-artifact@",
        "merge-multiple: true",
        "GITHUB_REF_NAME#c-",
        "Cargo.toml",
        "capi/Cargo.toml",
        "sha256sum",
        "> SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        assert!(release.contains(required), "missing {required}");
    }
    Ok(())
}

// Given public headers, when the workflow contract runs, then every header is staged and checked.
#[test]
fn archive_includes_each_public_header() -> Result<(), Box<dyn core::error::Error>> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let headers = public_headers()?;
    assert_ne!(headers.len(), 0);
    assert!(has_all_public_headers(&workflow));
    for header in headers {
        assert!(
            include.join(&header).is_file(),
            "public header does not exist: {header}"
        );
        assert!(workflow.contains("${header##*/}"));
    }
    for header in [
        "ricemath_nbody.h",
        "ricemath_nbody_hybrid.h",
        "ricemath_nbody_uncertain.h",
        "ricemath_nbody_x13.h",
    ] {
        assert!(
            include.join(header).is_file(),
            "missing expected header: {header}"
        );
    }
    Ok(())
}

// Given unsafe edits, when the checker runs, then a manual release or missing action pin is rejected.
#[test]
fn checker_rejects_manual_release_and_unpinned_actions() -> Result<(), Box<dyn core::error::Error>>
{
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    assert!(guarded_release(&workflow));
    for replacement in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!guarded_release(
            &workflow.replace(RELEASE_GUARD, replacement)
        ));
    }
    let checkout = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
    assert!(workflow.contains(checkout));
    assert!(!pinned_actions(
        &workflow.replace(checkout, "actions/checkout@v7")
    ));
    assert!(!pinned_actions(
        &workflow.replace(checkout, "actions/checkout")
    ));
    Ok(())
}

// Given the C guide, when read, then users can find platform archives and verify their checksums.
#[test]
fn prebuilt_archive_documentation() -> Result<(), Box<dyn core::error::Error>> {
    let docs = read_repo("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-nbody/releases",
        "ricemath-nbody-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing {target}");
    }
    Ok(())
}

// Given the workflow, when read, then it has 10 matrix entries, the fma-free level flags and the count of 10.
#[test]
fn level_archives_in_workflow() -> Result<(), Box<dyn core::error::Error>> {
    let workflow = read_repo(".github/workflows/c-release.yml")?;
    let build = job(&workflow, "build").ok_or("missing build")?;
    assert_eq!(build.matches("            level: ").count(), 10);
    assert_eq!(build.matches("            level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(
            build
                .matches(&format!("            level: {level}"))
                .count(),
            2
        );
    }
    for required in [
        "target: aarch64-pc-windows-msvc",
        "os: windows-11-arm",
        "-C target-cpu=${LEVEL} -C target-feature=-fma",
        "-arch=$arch -host_arch=$arch",
        "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
        "tests/c-archives/cpu.rs",
        "python/tests/test_replay.py",
        "RICEMATH_NBODY_LIB=",
        "built and not run",
        "name: c-archive-${{ matrix.target }}-${{ matrix.level }}",
    ] {
        assert!(build.contains(required), "missing {required}");
    }
    assert!(!build.contains("target-cpu=native"));
    let release = job(&workflow, "release").ok_or("missing release")?;
    assert!(release.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!release.contains("-eq 5"));
    let docs = read_repo("docs/c-api.md")?;
    let table = docs.find("| Archive |").ok_or("missing archive table")?;
    let normal = docs[table..].find("| Normal").ok_or("missing normal row")?;
    let v3 = docs[table..].find("x86-64-v3").ok_or("missing v3 row")?;
    assert!(normal < v3);
    assert!(docs.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    Ok(())
}
