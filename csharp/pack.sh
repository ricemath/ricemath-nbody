#!/usr/bin/env bash
# Packs RiceMath.Nbody into target/csharp/pkg, checks the metadata, then builds and runs the fixture replay
# against that package with no other package source and no library variable. Run by tools/gate.sh and nuget.yml.
# Usage: csharp/pack.sh [native-dir]   native-dir holds <rid>/native/<library file> for each platform;
# with no argument the library of this platform in target/release is used.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_NBODY_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }

native="${1:-}"
if [ -z "$native" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_nbody_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_nbody_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_nbody_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_nbody_capi.dylib ;;
    MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_nbody_capi.dll ;;
    *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/native"
  rm -rf "$native"
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"

rm -rf "$out/pkg" "$out/packages"
mkdir -p "$out/pkg"
dotnet pack csharp/src/RiceMath.Nbody.csproj -c Release -warnaserror -o "$out/pkg" -p:NativeDir="$native"
nupkg="$out/pkg/RiceMath.Nbody.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made (the csproj reads its version from Cargo.toml)" >&2; exit 1; }

# Metadata and contents of the package.
python3 -I - "$nupkg" "$version" "$native" <<'PY'
import os, re, sys, zipfile
nupkg, version, native = sys.argv[1:4]
z = zipfile.ZipFile(nupkg)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def need(cond, msg):
    if not cond:
        sys.exit("csharp/pack.sh: package check failed: " + msg)
need("<id>RiceMath.Nbody</id>" in spec, "id")
need(f"<version>{version}</version>" in spec, "version equals Cargo.toml")
need("<authors>Kevin J. Rice</authors>" in spec, "authors")
need("<description>" in spec and "<tags>" in spec, "description and tags")
need('<license type="expression">MIT OR Apache-2.0</license>' in spec, "licence expression")
need(re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-nbody"', spec), "repository url")
need(re.search(r"<projectUrl>https://ricemath.com/?</projectUrl>", spec), "project url")
need("<readme>README.md</readme>" in spec and "README.md" in names, "readme")
need("<dependency " not in spec, "no package dependency")
need(any(n.endswith("/RiceMath.Nbody.xml") for n in names), "XML documentation")
for rid in sorted(os.listdir(native)):
    for f in os.listdir(os.path.join(native, rid, "native")):
        need(f"runtimes/{rid}/native/{f}" in names, f"native file runtimes/{rid}/native/{f}")
PY

# Replay against the package: a local folder is the only package source.
dotnet restore csharp/package-test/RiceMath.Nbody.PackageTest.csproj --packages "$out/packages" --source "$out/pkg"
dotnet build csharp/package-test/RiceMath.Nbody.PackageTest.csproj --no-restore -c Release -warnaserror
dotnet "$out/bin/RiceMath.Nbody.PackageTest/Release/net10.0/RiceMath.Nbody.Tests.dll"
