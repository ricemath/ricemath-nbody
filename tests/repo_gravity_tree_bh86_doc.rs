//! Repository test (not in the crate package): the expansion document names the tree field.

const DOC: &str = include_str!("../docs/expansion/x13-tree-gpu-force-methods-unit.md");

#[test]
fn bh86_built_set_matches_owner_decision() {
    let code = concat!(
        include_str!("../src/lib.rs"),
        include_str!("../src/tree.rs")
    );
    assert!(code.contains("pub mod tree;") && code.contains("fn accelerations_tree_bh86<"));
    let to_build = DOC.split("## To build").nth(1).unwrap();
    for name in ["tree_sw94", "fmm_cgr99", "fmm_d02"] {
        assert!(!code.contains(&format!("fn accelerations_{name}")));
        assert!(to_build.contains(&format!("pub fn accelerations_{name}<")));
    }
}

#[test]
fn bh86_expansion_doc_entry_has_signature_and_citation() {
    let flat = DOC.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains(
        "pub fn accelerations_tree_bh86<T: Float>( mu: &[T], pos: &[[T; 3]], softening: T, \
         theta: T, work: TreeWork<'_, T>, acc: &mut [[T; 3]], ) -> Result<(), Error>"
    ));
    assert!(flat.contains("Barnes and Hut 1986, Nature 324:446; read: none; locator missing"));
}
