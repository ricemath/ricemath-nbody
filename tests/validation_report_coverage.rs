//! Every documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

/// Functions with a section in `docs/pages/functions.md` and no reference rows: each has a reason.
/// A name here must not be in the report.
const NOT_IN_REPORT: [(&str, &str); 8] = [
    (
        "add",
        "vector helper, checked by properties only; no reference rows",
    ),
    (
        "dot",
        "vector helper, checked by properties only; no reference rows",
    ),
    (
        "norm",
        "vector helper, checked by properties only; no reference rows",
    ),
    (
        "kick",
        "stage helper, checked by exact properties only; no reference rows",
    ),
    (
        "drift",
        "stage helper, checked by exact properties only; no reference rows",
    ),
    (
        "henon_units_hm86",
        "checked against the closed form t = sqrt(r^3 / (G M)) in the test; no reference rows",
    ),
    (
        "to_physical",
        "method of UnitSystem, checked by the round trip only; no reference rows",
    ),
    (
        "from_physical",
        "method of UnitSystem, checked by the round trip only; no reference rows",
    ),
];

fn root(path: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn documented() -> BTreeSet<String> {
    root("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported() -> BTreeSet<String> {
    root("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"function\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect()
}

/// Given the documented functions, when the report is read, then each is in the report or in the list.
#[test]
fn every_documented_function_is_in_the_report_or_in_the_list() {
    let (report, listed) = (
        reported(),
        BTreeSet::from(NOT_IN_REPORT.map(|(n, _)| n.to_string())),
    );
    let missing: Vec<_> = documented()
        .into_iter()
        .filter(|n| !report.contains(n) && !listed.contains(n))
        .collect();
    assert!(
        missing.is_empty(),
        "not in the report and not in NOT_IN_REPORT: {missing:?}"
    );
}

/// Given the list, when the report is read, then a name of the list is not in the report, has a
/// section, and has a reason.
#[test]
fn the_list_has_no_name_of_the_report_and_every_reason_is_given() {
    let (report, docs) = (reported(), documented());
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(
            docs.contains(name),
            "{name} has no section in docs/pages/functions.md"
        );
        assert!(reason.len() > 10, "{name}: no reason");
    }
}

/// Given the report, then each name of it is a documented function, and the two sets cover the pages.
#[test]
fn the_report_has_only_documented_functions() {
    let docs = documented();
    let extra: Vec<_> = reported()
        .into_iter()
        .filter(|n| !docs.contains(n))
        .collect();
    assert!(
        extra.is_empty(),
        "in the report, with no section: {extra:?}"
    );
    assert_eq!(reported().len() + NOT_IN_REPORT.len(), docs.len());
}

/// Given the pages, then none of them states the old number of functions of the report.
#[test]
fn no_page_gives_a_wrong_number_of_functions() {
    for file in ["README.md", "docs/c-api.md", "wasm/js/README.md"] {
        let text = root(file);
        assert!(!text.contains("covers the 19 functions"), "{file}");
        assert!(
            !text.contains("19 functions of the first release"),
            "{file}"
        );
        assert!(
            !text.contains("3,276 compared") && !text.contains("3276 comparison"),
            "{file}"
        );
        assert!(!text.contains("4.607e6, in units"), "{file}");
    }
}
