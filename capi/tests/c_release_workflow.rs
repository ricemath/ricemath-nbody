//! Offline checks of the C archive workflow and its release boundary.
use std::{fs, path::PathBuf};

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn workflow() -> Result<String, std::io::Error> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let guard = release.lines().find(|line| line.starts_with("    if:"));
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        .collect();
    text.contains("    tags: ['v*', 'c-v*']")
        && text.contains("\n  workflow_dispatch:\n")
        && text.contains("\npermissions:\n  contents: read\n")
        && build.contains("fail-fast: false")
        && TARGETS.iter().all(|target| build.contains(target))
        && !pins.is_empty()
        && pins.iter().all(|action| {
            action.split_once('@').is_some_and(|(_, rest)| {
                let sha = rest.split_whitespace().next().unwrap_or_default();
                sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        })
        && guard == Some(RELEASE_GUARD)
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
        && release.contains("sha256sum -- *.tar.gz *.zip > SHA256SUMS.txt")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
        && release.contains("--clobber")
        && !build.contains("gh release")
}

#[test]
fn given_workflow_when_checked_then_only_tag_pushes_release()
-> Result<(), Box<dyn core::error::Error>> {
    assert!(valid_workflow(&workflow()?));
    Ok(())
}

#[test]
fn given_unsafe_workflow_when_checked_then_manual_release_and_unpinned_actions_fail()
-> Result<(), Box<dyn core::error::Error>> {
    let good = workflow()?;
    assert!(valid_workflow(&good));
    for broken in [
        good.replace(RELEASE_GUARD, "    if: always()"),
        good.replace(
            RELEASE_GUARD,
            "    if: startsWith(github.ref, 'refs/tags/v')",
        ),
        good.replace(
            RELEASE_GUARD,
            "    if: github.event_name == 'workflow_dispatch'",
        ),
        good.replace(
            RELEASE_GUARD,
            &format!("{RELEASE_GUARD} || github.event_name == 'workflow_dispatch'"),
        ),
        good.replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7"),
        good.replace("@cf430e030ddbb5b0abf93d22962f4752f3646cd9", "@v7"),
        good.replace("@9000827ccba6bdab643e8b6fd33ac0654aef8333", "@v8"),
        good.replace("sha256sum -- *.tar.gz *.zip > SHA256SUMS.txt", "true"),
        good.replace("    tags: ['v*', 'c-v*']", "    tags: ['v*']"),
        good.replace("aarch64-unknown-linux-gnu", "unsupported-target"),
    ] {
        assert!(!valid_workflow(&broken));
    }
    Ok(())
}

#[test]
fn given_c_docs_when_read_then_archives_and_checksum_steps_exist()
-> Result<(), Box<dyn core::error::Error>> {
    let docs =
        fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-nbody/releases",
        "ricemath-nbody-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(docs.contains(required), "missing documentation: {required}");
    }
    Ok(())
}
