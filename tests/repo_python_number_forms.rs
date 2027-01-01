//! Repository-only number-form checks; the Rust package does not require Python.

use std::process::Command;

#[test]
fn given_rust_package_when_files_listed_then_python_checks_are_excluded()
-> Result<(), Box<dyn core::error::Error>> {
    let output = Command::new("cargo")
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let files = String::from_utf8(output.stdout)?;
    assert!(files.lines().any(|path| path == "src/lib.rs"));
    for path in [
        "tests/python_number_forms.rs",
        "tests/repo_python_number_forms.rs",
    ] {
        assert!(
            !files.lines().any(|file| file == path),
            "Python repository check included in the Rust package: {path}"
        );
    }
    Ok(())
}

fn python(script: &str) -> Result<(), Box<dyn core::error::Error>> {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[test]
fn given_catalogue_when_coverage_checked_then_form_or_page_reason()
-> Result<(), Box<dyn core::error::Error>> {
    python(
        r"
import csv, pathlib, runpy, subprocess, sys
root = pathlib.Path.cwd()
subprocess.run([sys.executable, '-I', 'tools/gen_python_number_forms.py', '--check'], check=True)
data = runpy.run_path('python/pyrmathnbody/_number_forms.py')
forms = dict(data['FORMS'])
forms.update({'hybrid_' + name: value for name, value in data['HYBRID_FORMS'].items()})
aliases = {'tiled_nhp07': 'accelerations_tiled_nhp07', 'tree_bh86': 'accelerations_tree_bh86'}
forms.update({aliases.get(name, name): value for name, value in data['X13_FORMS'].items()})
page = pathlib.Path('python/README.md').read_text()
with pathlib.Path('docs/number-forms.tsv').open() as stream:
    for row in csv.DictReader(stream, delimiter='\t'):
        name = row['function']
        if row['f64'] == '-':
            continue
        if name in forms:
            _, single, ratio = forms[name]
            assert single == (row['f32'] != '-'), name
            assert ratio == (row['ratio'] != '-'), name
        else:
            assert '| `' + name + '` |' in page, name
",
    )
}

#[test]
fn given_lossy_integer_when_rounded_then_error_before_native_call()
-> Result<(), Box<dyn core::error::Error>> {
    python(
        r"
import runpy
from fractions import Fraction
wrap = runpy.run_path('python/pyrmathnbody/_number_dispatch.py')['_wrap']
def native(r, r_crit):
    raise AssertionError('a lossy integer reached the native call')
call = wrap(native, native, (('r', 's'), ('r_crit', 's')), ratio=True)
for value in (2**53 + 1, Fraction(2**53 + 1)):
    for other in (1, 1.0):
        try:
            call(value, other)
        except ValueError as error:
            assert 'exactly' in str(error)
        else:
            raise AssertionError('a lossy integer was accepted')
",
    )
}

#[test]
fn given_plain_floats_when_dispatched_then_native_bits_preserved()
-> Result<(), Box<dyn core::error::Error>> {
    python(
        r"
import runpy, struct
wrap = runpy.run_path('python/pyrmathnbody/_number_dispatch.py')['_wrap']
def native(r, r_crit):
    return struct.pack('>dd', r, r_crit)
def single(r, r_crit):
    raise AssertionError('plain floats selected single precision')
call = wrap(native, single, (('r', 's'), ('r_crit', 's')), ratio=True)
for value in (0.0, -0.0, 0.1, float('inf'), float('-inf'), float('nan')):
    assert call(value, 1.0) == native(value, 1.0)
",
    )
}
