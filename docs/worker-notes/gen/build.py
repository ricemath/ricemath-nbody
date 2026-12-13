"""Write go/README.md and docs/perl.md (run from the repository root, after gen.py)."""

import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(__file__))
sys.path.insert(0, os.path.join(os.getcwd(), "tools"))
import check_pages  # noqa: E402
import gen  # noqa: E402
import pages  # noqa: E402

EX = json.load(open(os.path.join(os.path.dirname(__file__), "examples.json")))
S, SPEC, GOSIG = gen.S, gen.SPEC, gen.GOSIG
B = check_pages.B
NO_ERR = ("kick", "drift", "add", "sub", "scale", "dot", "cross", "norm")
NOVALUE = re.compile(r"\bNo [a-z]|\bno finite|has no\b")
WARN = []


def esc(t):
    return t.replace("|", "\\|")


def table(rows):
    out = ["| Name | Type | Unit | Meaning | Limits |", "| --- | --- | --- | --- | --- |"]
    out += ["| " + " | ".join(esc(c) for c in r) + " |" for r in rows]
    return "\n".join(out)


def input_rows(fn, names_types):
    """names_types: list of (display name, type, source bullet name)."""
    bullets = {n: t for n, t in S[fn]["inputs"]}
    rows = []
    for disp, typ, src in names_types:
        text = bullets.get(src)
        if text is None:
            WARN.append(f"{fn}: no bullet for {src}")
            text = "A value for the call."
        meaning, unit, limits = pages.split_input(src, text)
        rows.append((f"`{disp}`", f"`{typ}`", unit, meaning, limits))
    return rows


def example(lang, fn):
    if lang == "go":
        code, fence = EX["go"][fn], "go"
    else:
        code, fence = EX["perl"][fn], "perl"
    return f"```{fence}\n{code}\n```\n\n```text\n{EX['out'][fn].rstrip()}\n```"


# ---------- Go ----------
def go_section(fn):
    d, name = S[fn], pages.pascal(fn)
    full, types, res = GOSIG[fn]
    names = [(pages.camel(n), types.get(pages.camel(n), "?"), n) for n, _ in d["inputs"]]
    for disp, typ, src in names:
        if typ == "?":
            WARN.append(f"{fn}: no Go param {disp}")
    rows = input_rows(fn, names)
    for p in types:
        if p not in [r[0] for r in names]:
            WARN.append(f"{fn}: Go param {p} has no bullet")
    out = [f"### `{name}`", "", f"- {d['words']}", f"- **Call:** `{full}`",
           "- **Inputs:**", "", table(rows), "",
           f"- **Result:** Go type `{res or 'none'}`. {d['result']}"]
    if fn in NO_ERR:
        out.append("- **Errors:** none. The function returns no error.")
    else:
        out.append(f"- **Errors:** `{name}` returns `*InvalidInputError` when an input breaks a limit. "
                   "Test it with `errors.Is(err, nbody.ErrInvalidInput)`. Use `errors.As` to read `Name` (the input) and `Reason`. "
                   f"Cause: {d['fails']} Correct the input that `Name` gives.")
        if NOVALUE.search(d["fails"]):
            out.append("  Some of these causes give `*NoValueError` instead. Test it with `errors.Is(err, nbody.ErrNoValue)`. "
                       "The inputs are valid but no result exists. Change the physical set-up.")
    out.append("- **Single precision:** pass `float32` values to use single precision, or call `nbody." + name +
               "[float32](...)`. Go computes in `float64` and rounds each result to `float32`.")
    out += ["- **Example:**", "", example("go", fn), "", f"- **Method:** {d['method']}", ""]
    return "\n".join(out)


# ---------- Perl ----------
PKIND = {"mu": "mu list"}
SCALARS = {"softening", "dt", "h", "s", "a", "e", "gm", "r", "r_crit", "radius_sum", "mu_body", "mu_central", "mu_pair",
           "a1", "a2", "mu1", "mu2"}
PRES = {"scalar": "a number", "vec": "an array reference of three numbers", "pv": "a hash reference with `pos` and `vel`, each an array reference of three numbers",
        "rows3": "an array reference of three rows, each an array reference of three numbers", "pair": "a hash reference with `i`, `j` (zero-based body indices) and `distance`",
        "approach": "a hash reference with `time` and `distance`",
        "coll": "the collision time as a number, or `undef` when the bodies do not touch",
        "merge": "a hash reference with `mu`, `pos` and `vel`", "inplace": "no value; the changed arrays hold the result"}


def perl_type(fn, a):
    args, kind, show, _, pargs = SPEC[fn]
    written = set(show)
    if kind == "inplace" and fn not in ("kick", "drift", "to_jacobi", "from_jacobi"):
        written |= {"acc", "jpos", "jvel", "corr"}
    if a == "mu":
        return "array ref of numbers"
    if a == "steps":
        return "integer"
    if a in SCALARS:
        return "number"
    if a in ("pos", "vel", "acc", "jpos", "jvel", "out_pos", "out_vel", "pos_c", "vel_c", "corr"):
        t = "array ref of rows of three numbers"
        if a == "corr":
            t = "array ref `[pos_c, vel_c]` of two such arrays"
        return t + (", changed in place" if a in written else "")
    return "array ref of three numbers"


def perl_section(fn):
    d = S[fn]
    args, kind, show, _, pargs = SPEC[fn]
    pa = pargs or args
    rows = []
    bullets = {n: t for n, t in d["inputs"]}
    for a in pa:
        if a == "corr":
            text = bullets["pos_c"] + " and " + bullets["vel_c"]
            bullets["corr"] = text
        rows += input_rows(fn, [(a, perl_type(fn, a), a)]) if a in bullets else [(f"`{a}`", f"`{perl_type(fn, a)}`", "none", "A value for the call.", "none")]
        if a not in bullets:
            WARN.append(f"{fn}: perl arg {a} has no bullet")
    call = f"{fn}( {', '.join('$' + a for a in pa)} )"
    if kind != "inplace":
        call = "my $result = " + call
    out = [f"### `{fn}`", "", f"- {d['words']}", f"- **Call:** `{call};` from `Math::RiceMath::Nbody`; import it with `use Math::RiceMath::Nbody qw({fn});`.",
           "- **Inputs:**", "", table(rows), "", f"- **Result:** {PRES[kind]}. {d['result']}"]
    if fn in NO_ERR and fn not in ("kick", "drift"):
        out.append("- **Errors:** no input limit applies. A wrong argument count or a vector without three parts makes the call `croak` with a plain text message. "
                   "`undef` for a vector gives `Math::RiceMath::Nbody::Error::NullPointer`.")
    elif fn in ("kick", "drift"):
        out.append("- **Errors:** a wrong argument count or rows without three parts make the call `croak` with a plain text message. "
                   "The arrays keep the values the call changed before the failure.")
    else:
        out.append("- **Errors:** `Math::RiceMath::Nbody::Error::InvalidInput` when an input breaks a limit. Read `field` to see which input, and `reason` to see why. "
                   f"Cause: {d['fails']} Correct the input that `field` names.")
        if NOVALUE.search(d["fails"]):
            out.append("  Some of these causes give `Math::RiceMath::Nbody::Error::NoValue` instead. The inputs are valid but no result exists. Change the physical set-up.")
    out.append(f"- **Single precision:** `{fn}_f32` takes the same arguments. It rounds the inputs to single precision and returns Perl numbers.")
    out += ["- **Example:**", "", example("perl", fn), "", f"- **Method:** {d['method']}", ""]
    return "\n".join(out)


def accuracy(lang):
    rep = json.load(open("docs/validation-report.json"))
    rows = rep if isinstance(rep, list) else next(v for v in rep.values() if isinstance(v, list))
    worst = max(float(r["worst"]) for r in rows)
    total = sum(int(r["rows"]) for r in rows)
    funcs = len({r["function"] for r in rows})
    return (f"The results of the library were compared with reference values that were worked out with 60 digits in a separate program. "
            f"The comparison covers {funcs} functions in both number types and {total} test rows in all. "
            f"Each row allows an error of `k * eps * scale`: `eps` is the smallest step of the number type, `scale` is the size of the result, and `k` is a small factor kept with the row. "
            f"The largest error seen is {worst:.4g} times `eps * scale`, and every row is inside its limit. "
            f"This check measures agreement with the stated formulas. It does not measure how well a long run keeps its energy, and it does not measure speed.")


def release_notes(lang):
    extra = {"go": "The Go package ports every function of the library at version 0.1.1. No Go release is made yet, so `go get` does not work.",
             "perl": "The Perl module is at version 0.1.1 in this repository. It is not in CPAN."}[lang]
    return f"""## Release notes

Newest first. The full list is in [CHANGELOG.md]({B}CHANGELOG.md).

- **Unreleased**
  - The {'Go package' if lang == 'go' else 'Perl module'} is in this repository, with every function of the library.
  - New plain-language pages explain every function.
- **0.1.1** (2026-12-08)
  - {extra}
  - The Rust crate `ricemath-nbody` is on crates.io. The Python package `pyrmathnbody` and the JavaScript package `@ricemath/nbody` have version 0.1.1 (2026-12-11).
  - Fixes to the package files and the documentation.
- **0.1.0** (2026-12-08)
  - First release of the Rust crate. It holds the functions for accelerations, energy, momentum, centre of mass, leapfrog steps, Yoshida and triple-jump steps, Jacobi coordinates, close encounters and time scales.
  - Every function works with `f32` and `f64` numbers.
"""


DESC = re.search(r"## In plain words\n\n(.*?)\n\n", pages.FUN, re.S).group(1)
FOOT = f"{check_pages.FOOTER}\n\n{check_pages.MARKER}\n"
HELP = f"## Help\n\nAsk a question or report a fault on the [issues page]({B.replace('/blob/main/', '/issues')}).\n"


def words_list():
    m = re.search(r"## Words to know\n\n(.*?)\n\n## ", pages.FUN, re.S)
    return m.group(1)


def go_page():
    old = open("go/README.md").read()
    prog = re.search(r"```go\n.*?\n```\n\n```text\n.*?\n```", old, re.S).group(0)
    index = re.search(r"## Functions\n\n(\| Name.*?)\n\n## Errors", old, re.S).group(1)
    names = [pages.pascal(f) for f in pages.ORDER]
    index = re.sub(r"`(\w+)`", lambda m: f"[`{m.group(1)}`](#{m.group(1).lower()})" if m.group(1) in names else m.group(0), index)
    errprog = f"```go\n{EX['goerr']}```\n\n```text\n{EX['goerr_out'].rstrip()}\n```"
    secs = "\n".join(go_section(f) for f in pages.ORDER)
    return f"""# nbody, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/nbody.svg)](https://pkg.go.dev/ricemath.com/nbody)

{check_pages.LANGUAGES_LINE}

{DESC}

The Go package is `nbody`, with the module path `ricemath.com/nbody`. It works with `float32` and `float64`. It is a port of the Rust crate of this repository.

## Install

The Go package has no release today, so `go get` does not work yet. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-nbody.git
mkdir myapp && cd myapp
go mod init example.com/myapp
go work init . ../ricemath-nbody/go
```

- Go 1.24 or newer is needed. The package uses only the Go standard library and no C compiler, so it runs on each system that Go 1.24 supports.
- The workspace line `go work init` lets your program import the package from the checkout.
- Import line: `import nbody "ricemath.com/nbody"`

## Quick start

This program gets a result. It computes the pull on each body, then changes the speeds with it:

{prog}

This program shows an error. A call with no body gives `ErrInvalidInput`:

{errprog}

## Functions

All {len(pages.ORDER)} functions are listed here. Click a name to go to its section.

{index}

Words to know:

{words_list()}

{secs}
## Errors

Each function that can fail returns an `error` as its last result. The package has two sentinel values and two error types:

- `ErrInvalidInput` and `*InvalidInputError`: an input breaks a limit. The type has the fields `Name` (the input) and `Reason`. The text is `invalid input <name>: <reason>`.
- `ErrNoValue` and `*NoValueError`: the inputs are valid, but the result does not exist. The type has the field `Reason`. The text is `no value: <reason>`.

Test an error with `errors.Is(err, nbody.ErrInvalidInput)`. Read the fields with `errors.As(err, &bad)`, where `var bad *nbody.InvalidInputError`. The second program in Quick start shows both.

## Number types

- Each function takes `float32` or `float64` through the type set `Float`. Go finds the type from the arguments, so all float arguments of one call have the same type.
- A vector is `[3]T`. A list of bodies is `[][3]T`. A list of masses is `[]T`. The number of steps is `uint32`.
- Go computes the `float32` functions in `float64` and rounds the result. A Go result can differ from the Rust result in the last bits.
- The library does not convert units. Use one length unit and one time unit. `mu` is the mass times `G`, in length³ per time².

## Accuracy

{accuracy('go')}

The Go tests check each result against the same rows, with the same limits. A Go result can differ from the Rust result in the last bits, because the `math` functions of Go are not the same as the C maths library.

{release_notes('go')}
{HELP}
## Technical notes

- Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no promise of stability.
- The Go package has its own copy of each formula. It does not call the Rust code.
- `go test ./...` in the `go` folder runs the unit tests. It also runs every example block of this page and compares the printed result with the block after it.
- The documents [docs/go.md]({B}docs/go.md) and [INSTALL.md]({B}go/INSTALL.md) hold more detail for maintainers.

{FOOT}"""


def perl_page():
    old = open("docs/perl.md").read()
    first = re.search(r"```perl\n.*?^```\n\n<!-- expected output.*?-->\n```text\n.*?\n```", old, re.S | re.M).group(0)
    rows = re.findall(r"^\| `(\w+)` \| `(\w+)` \|(.*)\|$", old, re.M)
    idx = ["| f64 function | f32 function | Arguments | Result or changed arrays | Section |", "|---|---|---|---|---|"]
    for a, b, rest in rows:
        idx.append(f"| `{a}` | `{b}` |{rest}| [`{a}`](#{a}) |")
    errprog = """```perl
use Math::RiceMath::Nbody qw(hill_radius);

my $ok = eval { hill_radius( 1, 1, 0.1, 1 ); 1 };
my $error = $@;
printf "%s %d %s\\n", $error->kind_name, $error->status, $error->field;
```

```text
invalid_input 513 e
```"""
    err_start = old.index("## Errors")
    err_end = old.index("## Lint and tests")
    errors = old[err_start:err_end].rstrip()
    secs = "\n".join(perl_section(f) for f in pages.ORDER)
    tech_start = old.index("## Why this route")
    setup_end = old.index("## API")
    tech_old = old[tech_start:setup_end].replace("## Why this route", "### How the binding works").replace("## Setup", "### Build and install details")
    lint = old[old.index("## Lint and tests"):old.index("## Example")].replace("## Lint and tests", "### Lint and tests")
    return f"""# Math::RiceMath::Nbody, for Perl

{check_pages.LANGUAGES_LINE}

{DESC}

The Perl module is `Math::RiceMath::Nbody`. It works with `f64` numbers, and with single precision through the names that end in `_f32`.

## Install

The module is in this repository and in no package registry. Build the shared C library, then use the module from the checkout:

```sh
git clone https://github.com/ricemath/ricemath-nbody.git
cd ricemath-nbody
cargo build --release -p ricemath-nbody-capi
perl -Iperl/lib perl/examples/example.pl
```

- Perl 5.20 or newer is needed, and the module FFI::Platypus 2.00 or newer. Linux and macOS are supported: the C library is `target/release/libricemath_nbody_capi.so` or `.dylib`.
- To use another build of the C library, set the variable `RICEMATH_NBODY_LIB` to its absolute path before the first call.
- Import line: `use Math::RiceMath::Nbody qw(energy closest_pair);`. There is no default export.

## Quick start

This program gets results and also shows an error. Run it from the repository root with `perl -Iperl/lib perl/examples/example.pl`:

{first}

This shorter program shows only the error:

{errprog}

## Functions

All {len(pages.ORDER)} functions are listed here. Each name has an `f64` form and an `_f32` form.

- A vector is an array reference of three numbers. A list of bodies is an array reference of vectors. `mu` is an array reference of numbers.
- Allocate work and output arrays with one three-part row for each body before the call. The binding writes the results back into them.
- `steps` is an integer from 0 to 4294967295. `softening` is finite and at least 0. Use consistent units: `mu` is mass times `G` in length³ per time².

{chr(10).join(idx)}

Words to know:

{words_list()}

{secs}
{errors.replace('Catch a call with `eval`', 'Catch a call with `eval`')}

## Number types

- The plain names use `f64` (double precision). The names that end in `_f32` round the inputs to single precision and return the single-precision results as Perl numbers.
- Perl numbers are doubles. The binding packs them into C buffers of the chosen type.
- `steps` is an unsigned 32-bit integer. A vector must have exactly three numbers.
- The binding does not convert units.

## Accuracy

{accuracy('perl')}

The Perl module has no formulas of its own. It calls the C library, so its results are the results of the Rust code.

{release_notes('perl')}
{HELP}
## Technical notes

{tech_old.strip()}

{lint.strip()}

The test `perl/t/20-docs.t` also runs each example block of the function sections and compares its output with the block after it.

{FOOT}"""


def main():
    g, p = go_page(), perl_page()
    open("go/README.md", "w").write(g)
    open("docs/perl.md", "w").write(p)
    print("\n".join(WARN) or "no warnings")


if __name__ == "__main__":
    main()
