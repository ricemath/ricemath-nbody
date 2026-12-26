//! Repository test (not in the crate package): the expansion document names the tiled field.

const DOC: &str = include_str!("../docs/expansion/x13-tree-gpu-force-methods-unit.md");

#[test]
fn nhp07_doc_entry_is_built_with_signature() {
    let flat = DOC.split_whitespace().collect::<Vec<_>>().join(" ");
    let built = flat.split("## To build").next().unwrap();
    assert!(built.contains(
        "pub fn accelerations_tiled_nhp07<T: Float>(mu: &[T], pos: &[[T; 3]], softening: T, \
         tile: usize, acc: &mut [[T; 3]]) -> Result<(), Error>"
    ));
    assert!(built.contains("Nyland, Harris and Prins 2007") && built.contains("read: none"));
    assert!(
        !flat
            .split("## To build")
            .nth(1)
            .unwrap()
            .contains("accelerations_tiled_nhp07")
    );
}
