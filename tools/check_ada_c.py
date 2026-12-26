"""Check that the Ada page names the C library when ada/src imports C functions.

Standard library only. Usage:
  python3 -I tools/check_ada_c.py              check the repository
  python3 -I tools/check_ada_c.py --self-test  check the check (a false page must fail)
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ADA_SRC = ROOT / "ada" / "src"
PAGES = [ROOT / "docs" / "ada.md", ROOT / "README.md", ROOT / "docs" / "pages" / "functions.md"]
ADA_PAGE = ROOT / "docs" / "ada.md"

C_IMPORT = re.compile(r"Convention\s*=>\s*C\b")
# A page that says the Ada library needs no C library (in any of its forms).
NO_C_CLAIM = re.compile(
    r"(does not call the (Rust or )?C library"
    r"|needs no C (library|code)"
    r"|no C library is needed"
    r"|without the C library)",
    re.IGNORECASE,
)
LINK_LINE = re.compile(r"-largs\s+-L\S+\s+-lricemath_nbody_capi\b")


def ada_unit_name(stem: str) -> str:
    """Turn a file stem such as ricemath_nbody-generic_real into Ricemath_Nbody.Generic_Real."""
    parts = stem.replace("-", ".").split(".")
    return ".".join("_".join(word.capitalize() for word in part.split("_")) for part in parts)


def c_importing_units(src_dir: pathlib.Path) -> list[str]:
    """Return the Ada package names of the files in src_dir that import C."""
    return [
        ada_unit_name(path.stem)
        for path in sorted(src_dir.glob("*.ad[sb]"))
        if C_IMPORT.search(path.read_text(encoding="utf-8"))
    ]


def check_page(text: str, c_units: list[str]) -> list[str]:
    """Return the list of errors of one Ada page for the given C-importing packages."""
    errors = []
    if NO_C_CLAIM.search(text) and c_units:
        errors.append("the page says that no C library is needed, but ada/src imports C")
    if c_units:
        errors.extend(
            f"the page does not name the package {unit}" for unit in c_units if unit not in text
        )
        if "libricemath_nbody_capi" not in text:
            errors.append("the page does not name the C library libricemath_nbody_capi")
        if not LINK_LINE.search(text):
            errors.append(
                "the page has no complete link line with -largs -L<dir> -lricemath_nbody_capi"
            )
    return errors


def self_test() -> int:
    """Check that a false page fails and a true page passes."""
    units = ["Ricemath_Nbody.Generic_Real"]
    false_page = "It is a native port. It does not call the Rust or C library.\n"
    true_page = (
        "The package `Ricemath_Nbody.Generic_Real` imports C functions "
        "from libricemath_nbody_capi.\n"
        "gnatmake -o p p.adb -largs -L<copy>/target/release -lricemath_nbody_capi\n"
    )
    if not check_page(false_page, units):
        print("check_ada_c self-test FAIL: a false page passed")
        return 1
    true_errors = check_page(true_page, units)
    if true_errors:
        print("check_ada_c self-test FAIL: a true page failed: " + "; ".join(true_errors))
        return 1
    print("check_ada_c self-test PASS")
    return 0


def main() -> int:
    """Run the self-test with --self-test, otherwise check the repository pages."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    units = c_importing_units(ADA_SRC)
    errors = []
    for page in PAGES:
        text = page.read_text(encoding="utf-8")
        if page == ADA_PAGE:
            errors += [f"{page.relative_to(ROOT)}: {e}" for e in check_page(text, units)]
        elif NO_C_CLAIM.search(text) and units:
            errors.append(
                f"{page.relative_to(ROOT)}: says that no C library is needed, but ada/src imports C"
            )
    if errors:
        print("\n".join(errors))
        return 1
    if units:
        print("check_ada_c: C imports in " + ", ".join(units)
              + "; the Ada page names the C library PASS")
    else:
        print("check_ada_c: no C imports in ada/src; no C library is needed PASS")
    return self_test()


if __name__ == "__main__":
    sys.exit(main())
