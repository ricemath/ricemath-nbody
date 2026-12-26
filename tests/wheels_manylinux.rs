//! Offline contracts for the library's platform workflows.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn repository_workflows_available() -> bool {
    if Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github/workflows")
        .is_dir()
    {
        return true;
    }
    assert!(
        std::env::var_os("RICEMATH_REPO_TESTS").is_none(),
        "repository workflows are missing"
    );
    eprintln!("SKIP: workflow contracts require the repository checkout");
    false
}

#[test]
fn platform_workflows_are_local_and_portable() {
    if !repository_workflows_available() {
        return;
    }
    // Given all workflows, when inspected, then actions are pinned and runners are supported.
    for entry in
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "yml") {
            continue;
        }
        let text = fs::read_to_string(path).unwrap();
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{forbidden}");
        }
        for line in text.lines() {
            if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses: ") {
                let (name, revision) = action.split_once('@').unwrap();
                assert!(!name.contains("/.github/workflows/"));
                let pin = revision.split_whitespace().next().unwrap();
                assert_eq!(pin.len(), 40);
                assert!(pin.bytes().all(|byte| byte.is_ascii_hexdigit()));
            }
        }
    }
}

#[test]
fn release_matrix_comes_from_pinned_template() {
    if !repository_workflows_available() {
        return;
    }
    // Given the pinned template, when adapted, then only this library's env values differ.
    let source = read("docs/sources/ci-template/release-ci.yml");
    let expected = source
        .replace("ricemath-roots", "ricemath-nbody")
        .replace("ricemath_roots", "ricemath_nbody")
        .replace("pyrmathroots", "pyrmathnbody")
        .replace("  LIB_REPLAY_EXAMPLE: catalog_results\n", "")
        // The Alpine job passes its --config values with double quotes (see release_ci_alpine_config.rs).
        .replace(
            r#"              cargo package --no-verify --allow-dirty --locked --config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'"#,
            r#"              cargo package --no-verify --allow-dirty --locked --config "patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"""#,
        )
        .replace(
            r#"              (cd "$crate_dir" && CARGO_TARGET_DIR=/tmp/target/package-test cargo test --release --config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"')"#,
            r#"              (cd "$crate_dir" && CARGO_TARGET_DIR=/tmp/target/package-test cargo test --release --config "patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"")"#,
        );
    assert_eq!(read(".github/workflows/release-ci.yml"), expected);
    let source = read("docs/sources/ci-template/c-release.yml");
    // Given the C template, when adapted, then the uncertain header is staged, compiled and listed.
    // The template is a shared copy and stays unchanged, so these exact lines are added here.
    let expected = source
        .replace("ricemath-roots", "ricemath-nbody")
        .replace("ricemath_roots", "ricemath_nbody")
        .replace(
            "          cp capi/include/\"$LIB_HEADER\" \"$package/include/\"\n",
            "          cp capi/include/\"$LIB_HEADER\" \"$package/include/\"\n          cp capi/include/ricemath_nbody_uncertain.h \"$package/include/\"\n",
        )
        .replace(
            "            grep -q \"include/$LIB_HEADER\" listing.txt\n",
            "            grep -q \"include/$LIB_HEADER\" listing.txt\n            grep -q \"include/ricemath_nbody_uncertain.h\" listing.txt\n",
        )
        .replace(
            "          if [[ \"$TARGET\" != x86_64-apple-darwin ]]; then\n",
            "          echo '#include \"ricemath_nbody_uncertain.h\"' | cc -std=c99 -Wall -Wextra -Werror -pedantic \"${flags[@]}\" -I \"$PACKAGE/include\" -x c -fsyntax-only -\n          echo '#include \"ricemath_nbody_uncertain.h\"' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic \"${flags[@]}\" -I \"$PACKAGE/include\" -x c++ -fsyntax-only -\n          if [[ \"$TARGET\" != x86_64-apple-darwin ]]; then\n",
        );
    // Given the level and ARM64 additions, when compared, then every other template line stays, in order.
    // These template lines are changed on purpose: the architecture choice, the archive count and
    // list, the release text and the artifact name.
    let changed = [
        "$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath",
        "-arch=x64 &&",
        "for target in ",
        "-eq 5",
        "--notes '",
        "name: c-archive-${{ matrix.target }}",
        "target/capi-smoke-static",
        "LD_LIBRARY_PATH=",
        "if: runner.os == 'Windows'",
    ];
    let actual = read(".github/workflows/c-release.yml");
    let mut have = actual.lines().map(str::trim);
    for line in expected.lines().map(str::trim) {
        if changed.iter().any(|mark| line.contains(mark)) {
            continue;
        }
        assert!(
            have.any(|candidate| candidate == line),
            "template line lost: {line}"
        );
    }
}

#[test]
fn wheels_use_template_builds_and_nbody_replay() {
    if !repository_workflows_available() {
        return;
    }
    // Given every wheel platform, when built, then its installed wheel runs the nbody replay.
    let text = read(".github/workflows/wheels.yml");
    let source = read("docs/sources/ci-template/wheels.yml");
    let matrix = |value: &str| {
        value
            .split_once("        include:\n")
            .unwrap()
            .1
            .split_once("    steps:\n")
            .unwrap()
            .0
            .to_owned()
    };
    assert_eq!(matrix(&text), matrix(&source));
    // The extra jobs (sdist, freethreaded) follow the build job; the counts are for the build job.
    let build = text.split_once("\n  sdist:\n").unwrap().0;
    assert_eq!(build.matches("--example fixture_results").count(), 2);
    assert_eq!(build.matches("python/tests/test_replay.py").count(), 2);
    assert_eq!(build.matches("python/tests/test_pyo3_wheel.py").count(), 2);
    assert!(text.contains("export RUSTUP_TOOLCHAIN=stable"));
    assert!(text.contains("RUSTUP_TOOLCHAIN: stable"));
    assert_eq!(
        build
            .matches("-m maturin build --release --locked --out ../wheelhouse")
            .count(),
        2
    );
    // Given the extra jobs, when inspected, then their artifacts start with extra- and no job
    // other than the build job feeds publish.
    let extra = text.split_once("\n  sdist:\n").unwrap().1;
    let extra = extra.split_once("\n  publish:\n").unwrap().0;
    assert!(extra.contains("name: extra-sdist"));
    assert!(extra.contains("name: extra-freethreaded-"));
    assert!(!extra.contains("name: wheels-"));
    assert!(extra.contains("--no-default-features --features free-threaded"));
    for forbidden in [
        "catalog",
        "pyrmathroots",
        "ricemath-roots",
        "wheel_replay.py",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}");
    }
    let publish = text.split_once("\n  publish:\n").unwrap().1;
    for required in [
        "name: pypi",
        "https://pypi.org/p/pyrmathnbody",
        "id-token: write",
        "pyrmathnbody-*",
        "packages-dir: dist",
    ] {
        assert!(publish.contains(required), "{required}");
    }
}

#[test]
fn maven_distribution_is_tag_gated_and_replays_each_platform() {
    if !repository_workflows_available() {
        return;
    }
    // Given the Maven workflow, when inspected, then publishing waits for jar replay on the C matrix.
    let text = read(".github/workflows/maven.yml");
    let c = read(".github/workflows/c-release.yml");
    // The Windows ARM64 C archive has no Maven or NuGet platform yet, so it is not required here.
    for line in c.lines().filter(|line| {
        (line.trim_start().starts_with("- target:") || line.trim_start().starts_with("os:"))
            && !line.contains("aarch64-pc-windows-msvc")
            && !line.contains("windows-11-arm")
    }) {
        assert!(text.contains(line), "missing platform: {line}");
    }
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let publish = text.split_once("\n  publish:\n").unwrap().1;
    for required in [
        "needs: replay",
        "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')",
        "environment: maven-central",
        "Maven Central secrets are not set",
        "already on Maven Central",
        "mvn --batch-mode",
    ] {
        assert!(
            publish.contains(required),
            "missing publish guard: {required}"
        );
    }
    for required in [
        "merge-multiple: true",
        "com.ricemath.nbody.NBodyTest",
        "-Djava.library.path=",
    ] {
        assert!(
            text.contains(required),
            "missing jar replay step: {required}"
        );
    }
    assert!(!text.contains("uses: ricemath/"));
}

#[test]
fn nuget_distribution_is_tag_gated_and_replays_each_platform() {
    if !repository_workflows_available() {
        return;
    }
    // Given the NuGet workflow, when inspected, then only a tag publishes after a replay on the C matrix.
    let text = read(".github/workflows/nuget.yml");
    let c = read(".github/workflows/c-release.yml");
    // The Windows ARM64 C archive has no Maven or NuGet platform yet, so it is not required here.
    for line in c.lines().filter(|line| {
        (line.trim_start().starts_with("- target:") || line.trim_start().starts_with("os:"))
            && !line.contains("aarch64-pc-windows-msvc")
            && !line.contains("windows-11-arm")
    }) {
        assert!(text.contains(line), "missing platform: {line}");
    }
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let (before, publish) = text.split_once("\n  publish:\n").unwrap();
    for required in [
        "needs: replay",
        "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')",
        "environment: nuget",
        "The NuGet secret is not set",
        "already on NuGet",
        "dotnet nuget push",
    ] {
        assert!(
            publish.contains(required),
            "missing publish guard: {required}"
        );
    }
    assert!(!before.contains("nuget push"));
    assert!(before.contains("merge-multiple: true"));
    assert!(before.contains("PackageTest.csproj"));
    assert!(!text.contains("uses: ricemath/"));
}
