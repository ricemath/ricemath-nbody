//! The named number forms have an uncertainty form or a stated reason.
#![cfg(test)]

#[test]
fn named_functions_have_resolved_uncertainty_marks() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("Cargo manifest directory");
    let root = std::path::Path::new(&manifest_dir);
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number-form lists are absent from this unpacked package");
        return;
    }
    let groups: &[(&str, &[&str])] = &[
        ("jacobi", &["from_jacobi", "to_jacobi", "wisdom_holman"]),
        (
            "leapfrog",
            &["leapfrog_dkd", "leapfrog_kdk", "leapfrog_kdk_compensated"],
        ),
        ("stages", &["drift", "kick"]),
        (
            "timescales",
            &["min_crossing_time", "min_free_fall_time", "min_pair_period"],
        ),
        ("tree", &["accelerations_tree_bh86"]),
        ("units", &["to_henon_hm86"]),
        ("vector", &["add", "cross", "dot", "norm", "sub"]),
    ];
    for (module, names) in groups {
        let text = std::fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        let reason = text
            .lines()
            .next()
            .unwrap()
            .split('\t')
            .position(|c| c == "reason")
            .unwrap();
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
