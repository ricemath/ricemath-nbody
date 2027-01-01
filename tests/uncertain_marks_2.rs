//! The remaining number forms have a form or a stated reason.
#![cfg(test)]

#[test]
fn named_functions_have_resolved_uncertainty_marks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number-form lists are absent from this unpacked package");
        return;
    }
    let groups: &[(&str, &[&str])] = &[
        (
            "composition",
            &[
                "suzuki4",
                "suzuki6",
                "triple_jump6",
                "triple_jump8",
                "yoshida4",
                "yoshida6",
            ],
        ),
        ("encounter", &["closest_pair"]),
        ("gravity", &["accelerations"]),
        ("gravity_tiled", &["accelerations_tiled_nhp07"]),
        ("hybrid", &["hybrid_c99", "hybrid_dll98"]),
        (
            "invariants",
            &[
                "angular_momentum",
                "center_of_mass",
                "inertia_tensor",
                "moment_of_inertia",
                "moment_of_inertia_rate",
                "momentum",
                "to_center_of_mass_frame",
            ],
        ),
    ];
    for (module, names) in groups {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        let header: Vec<_> = text.lines().next().unwrap().split('\t').collect();
        let reason = header.iter().position(|c| *c == "reason").unwrap();
        for name in *names {
            let row = text
                .lines()
                .skip(1)
                .find(|line| line.split('\t').next() == Some(name));
            let row = row.unwrap_or_else(|| panic!("{module}::{name}: absent row"));
            let reason = row.split('\t').nth(reason).unwrap();
            assert!(
                !reason.to_lowercase().contains("to do"),
                "{module}::{name}: {reason}"
            );
        }
    }
}
