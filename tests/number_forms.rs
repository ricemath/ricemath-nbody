//! Given/When/Then checks of the reviewed number forms and unchanged numerical results.

use ricemath_nbody::{
    Error, ExactNumber, Fraction, accelerations, accelerations_ratio, hill_radius,
    hill_radius_ratio, leapfrog_kdk, leapfrog_kdk_ratio,
};
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn each_list_has_forms_or_reasons_without_placeholders() {
    // Given the reviewed lists, when each row is read, then every missing form has a reason.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        println!("number-form lists are absent from the packaged crate; skipping catalog check");
        return;
    }
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "tsv") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        for line in source.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: {line}", path.display());
            assert!(!cells.contains(&"?"), "{}: {line}", path.display());
            assert_ne!(cells[0], "");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{}: {line}", path.display());
            }
        }
    }
}

#[test]
fn generated_forms_and_documentation_readers_are_current() {
    // Given the generated files, when their checker runs, then no regeneration is needed.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_number_forms.py").is_file() {
        println!("number-form tools are absent from the packaged crate; skipping generator check");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    // Generated names are excluded by declaration, while hand-written suffix names stay checked.
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy; p = runpy.run_path('tools/check_pages.py'); assert p['crate_functions']('pub use gravity::{energy, energy_ratio, manual_ratio};') == ['energy', 'manual_ratio']; d = runpy.run_path('tools/lint/check_fn_docs.py'); assert d['check_source']('src/manual.rs', 'pub fn manual_ratio() {}')",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn exact_mass_ratios_preserve_acceleration_and_integrator_output_bits() {
    // Given exact masses and a step, when wrappers run, then every output has the plain bits.
    let pos = [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let vel = [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]];
    let (mut expected, mut actual) = ([[0.0; 3]; 2], [[0.0; 3]; 2]);
    accelerations(&[0.5, 1.0], &pos, 0.25, &mut expected).unwrap();
    accelerations_ratio(
        &[(1_i64, 2_i64), (1, 1)],
        &pos,
        (1_i64, 4_i64),
        &mut actual,
        &mut [0.0; 2],
    )
    .unwrap();
    assert_eq!(
        actual.map(|v| v.map(f64::to_bits)),
        expected.map(|v| v.map(f64::to_bits))
    );
    let (mut plain_pos, mut ratio_pos, mut plain_vel, mut ratio_vel) = (pos, pos, vel, vel);
    leapfrog_kdk(
        &[1.0, 1.0],
        &mut plain_pos,
        &mut plain_vel,
        &mut expected,
        0.0,
        0.125,
        2,
    )
    .unwrap();
    leapfrog_kdk_ratio(
        &[1_i64, 1_i64],
        &mut ratio_pos,
        &mut ratio_vel,
        &mut actual,
        0_i32,
        (1_i64, 8_i64),
        2,
        &mut [0.0; 2],
    )
    .unwrap();
    for (ratio, plain) in [
        (ratio_pos, plain_pos),
        (ratio_vel, plain_vel),
        (actual, expected),
    ] {
        assert_eq!(
            ratio.map(|v| v.map(f64::to_bits)),
            plain.map(|v| v.map(f64::to_bits))
        );
    }
}

#[test]
fn scalar_ratios_round_once_and_invalid_exact_inputs_fail() {
    // Given fractional and integer inputs, when converted, then results agree or name the input.
    let plain = hill_radius(2.0_f64, 1.0 / 3.0, 3.0, 1_000.0).unwrap();
    let ratio = hill_radius_ratio(2_i32, (1_i64, 3_i64), 3_i64, 1_000_i32).unwrap();
    assert_eq!(ratio.to_bits(), plain.to_bits());
    for result in [
        hill_radius_ratio(2_i32, (1_i64, 0_i64), 3_i32, 1_000_i32),
        hill_radius_ratio(2_i64, 9_007_199_254_740_993_i64, 3_i64, 1_000_i64),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name: "e", .. })));
    }
    let pos = [[0.0; 3]];
    let mut acc = [[7.0; 3]];
    let result = accelerations_ratio(&[1_i32], &pos, 0_i32, &mut acc, &mut []);
    assert!(result.is_err());
    assert_eq!(acc.map(|v| v.map(f64::to_bits)), [[7.0_f64.to_bits(); 3]]);
}

#[test]
fn exact_number_conversion_rejects_unrepresentable_integers() {
    // Given integer inputs, when converted to f64, then only exactly representable values succeed.
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}
