//! Barnes-Hut tree field. Reference: the mpmath 60-digit direct pair sum of
//! `tools/oracle/gen_tree.py` (`tests/data/tree.tsv`), independent of the crate.

use ricemath_nbody::Error;
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};

type Acc = Result<Vec<[f64; 3]>, Error>;

fn run(mu: &[f64], pos: &[[f64; 3]], eps: f64, theta: f64) -> Acc {
    let (mut nodes, mut order) = (vec![TreeNode::EMPTY; 4096], vec![0; mu.len()]);
    let mut acc = vec![[f64::NAN; 3]; mu.len()];
    let work = TreeWork {
        nodes: &mut nodes,
        order: &mut order,
    };
    accelerations_tree_bh86(mu, pos, eps, theta, work, &mut acc).map(|()| acc)
}

#[test]
fn bh86_matches_reference() {
    let rows: Vec<Vec<f64>> = include_str!("data/tree.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(|s| s.parse().unwrap()).collect())
        .collect();
    let mu: Vec<f64> = rows.iter().map(|v| v[0]).collect();
    let pos: Vec<[f64; 3]> = rows.iter().map(|v| [v[1], v[2], v[3]]).collect();
    // The largest error of one body, relative to the size of its reference vector.
    let worst = |theta: f64| {
        let got = run(&mu, &pos, 0.05, theta).unwrap();
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        got.iter().zip(&rows).fold(0.0, |m, (g, row)| {
            let d = [g[0] - row[4], g[1] - row[5], g[2] - row[6]];
            f64::max(m, norm(&d) / norm(&row[4..]))
        })
    };
    assert!(worst(0.0) < 1e-12);
    // The monopole error of this system; the lower bound shows that cells are used.
    assert!(worst(0.3) < 1e-2);
    assert!(worst(0.7) < 1e-1 && worst(0.7) > 1e-6);
    // A very wide angle never uses a cell that holds the body itself.
    assert!(worst(1e6).is_finite());
}

#[test]
fn bh86_edge_cases() {
    let name = |r: Acc| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(run(&[], &[], 0.1, 0.5)), "mu");
    let one = run(&[1.0], &[[1.0, 2.0, 3.0]], 0.0, 0.5);
    assert_eq!(one.unwrap(), [[0.0; 3]]);
    // Coincident bodies: zero mutual pull with softening, an error without it.
    let same = [[1.0; 3]; 3];
    assert_eq!(run(&[1.0; 3], &same, 0.1, 0.5).unwrap(), [[0.0; 3]; 3]);
    let bad = run(&[1.0; 3], &same, 0.0, 0.5);
    assert!(matches!(bad, Err(Error::NoValue { .. })));
    // Bodies closer than the depth limit can separate.
    let near = [[0.0; 3], [1e-30, 0.0, 0.0], [1.0, 0.0, 0.0]];
    assert!(run(&[1.0; 3], &near, 0.1, 0.0).is_ok());
    assert_eq!(name(run(&[1.0], &[], 0.1, 0.5)), "pos");
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], -1.0, 0.5)), "softening");
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], 0.1, f64::NAN)), "theta");
    // f32, and every work slice is checked.
    let pos = [[0.0_f32; 3], [1.0, 0.0, 0.0]];
    for (n, o, a, want) in [(2, 2, 2, "nodes"), (8, 1, 2, "order"), (8, 2, 1, "acc")] {
        let (mut nodes, mut order) = (vec![TreeNode::EMPTY; n], vec![0; o]);
        let mut acc = vec![[0.0; 3]; a];
        let work = TreeWork {
            nodes: &mut nodes,
            order: &mut order,
        };
        let got = accelerations_tree_bh86(&[1.0, 1.0], &pos, 0.0, 0.5, work, &mut acc);
        assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == want));
    }
}

const DOC: &str = include_str!("../docs/expansion/x13-tree-gpu-force-methods-unit.md");

#[test]
fn bh86_built_set_matches_owner_decision() {
    let code = [
        include_str!("../src/lib.rs"),
        include_str!("../src/tree.rs"),
    ]
    .concat();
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
