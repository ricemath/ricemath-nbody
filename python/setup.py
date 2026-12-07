"""Build the platform wheel `pyrmnbody` with the C library of `capi/` inside.

The `build_py` step runs `cargo build --release --locked -p ricemath-nbody-capi` with the
manifest of the repository root and copies the shared library into `pyrmnbody/_lib/` of the
build copy.
`CARGO_BUILD_TARGET` selects `target/<triple>/release/`. The wheel tag is
`py3-none-<platform>`: the package is pure Python over a platform library.
"""

import importlib
import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    bdist_wheel = importlib.import_module("wheel.bdist_wheel").bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LIBRARIES = {
    "darwin": "libricemath_nbody_capi.dylib",
    "win32": "ricemath_nbody_capi.dll",
}


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    return LIBRARIES.get(sys.platform, "libricemath_nbody_capi.so")


def release_dir() -> Path:
    """Return the cargo release folder, under the target triple when one is set."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    target = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
    return target / triple / "release" if triple else target / "release"


def copy_licences() -> None:
    """Copy the licence files of the repository root next to this file for the metadata."""
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        source = ROOT / name
        if source.is_file():
            shutil.copyfile(source, HERE / name)


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and put it into the package folder of the build."""

    def run(self) -> None:
        """Run cargo, the normal `build_py`, then copy the library into `_lib/`."""
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [
                *("cargo", "build", "--release", "--locked"),
                *("--manifest-path", manifest, "-p", "ricemath-nbody-capi"),
            ]
        )
        library = release_dir() / library_name()
        if not library.is_file():
            message = f"cargo build did not produce {library}"
            raise FileNotFoundError(message)
        super().run()
        destination = Path(self.build_lib) / "pyrmnbody" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / library.name)


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific: the wheel holds a native library."""

    def has_ext_modules(self) -> bool:
        """Return True, so the wheel is never tagged `-any`."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes loads the library, no Python ABI is used."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of the build and drop the interpreter and ABI tags."""
        if not self.distribution.has_ext_modules():
            message = "the wheel holds a native library and must be platform specific"
            raise RuntimeError(message)
        _, _, platform = super().get_tag()
        return "py3", "none", platform


copy_licences()
setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
