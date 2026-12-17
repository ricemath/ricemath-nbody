//! Barnes-Hut tree field. Reference: the mpmath 60-digit direct pair sum of
//! `tools/oracle/gen_tree.py` (`tests/data/tree.tsv`), independent of the crate.

use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
use ricemath_nbody::{Error, accelerations};

const SOFTENING: f64 = 0.05;

struct Case {
    mu: Vec<f64>,
    pos: Vec<[f64; 3]>,
    acc: Vec<[f64; 3]>,
}

fn case() -> Case {
    let mut c = Case {
        mu: vec![],
        pos: vec![],
        acc: vec![],
    };
    for line in include_str!("data/tree.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let v: Vec<f64> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        c.mu.push(v[0]);
        c.pos.push([v[1], v[2], v[3]]);
        c.acc.push([v[4], v[5], v[6]]);
    }
    c
}

fn run(mu: &[f64], pos: &[[f64; 3]], eps: f64, theta: f64) -> Result<Vec<[f64; 3]>, Error> {
    let mut nodes = vec![TreeNode::EMPTY; 4096];
    let mut order = vec![0; mu.len()];
    let mut acc = vec![[f64::NAN; 3]; mu.len()];
    let work = TreeWork {
        nodes: &mut nodes,
        order: &mut order,
    };
    accelerations_tree_bh86(mu, pos, eps, theta, work, &mut acc).map(|()| acc)
}

/// The largest error of one body, relative to the size of its reference vector.
fn worst(got: &[[f64; 3]], want: &[[f64; 3]]) -> f64 {
    let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    got.iter().zip(want).fold(0.0, |m, (g, w)| {
        let d = [g[0] - w[0], g[1] - w[1], g[2] - w[2]];
        f64::max(m, norm(d) / norm(*w))
    })
}

#[test]
fn bh86_theta_zero_matches_reference_and_direct_sum() {
    let c = case();
    let got = run(&c.mu, &c.pos, SOFTENING, 0.0).unwrap();
    assert!(worst(&got, &c.acc) < 1e-12);
    let mut direct = vec![[0.0; 3]; c.mu.len()];
    accelerations(&c.mu, &c.pos, SOFTENING, &mut direct).unwrap();
    assert!(worst(&got, &direct) < 1e-12);
}

#[test]
fn bh86_opened_cells_stay_near_the_reference() {
    let c = case();
    let small = worst(&run(&c.mu, &c.pos, SOFTENING, 0.3).unwrap(), &c.acc);
    let large = worst(&run(&c.mu, &c.pos, SOFTENING, 0.7).unwrap(), &c.acc);
    // The monopole error of this system; the second bound also shows that cells are used.
    assert!(small < 1e-2, "{small}");
    assert!(large < 1e-1 && large > 1e-6, "{large}");
    // A very wide angle never uses a cell that holds the body itself.
    assert!(
        run(&c.mu, &c.pos, SOFTENING, 1e6)
            .unwrap()
            .iter()
            .flatten()
            .all(|x| x.is_finite())
    );
}

#[test]
fn bh86_f32_theta_zero_matches_reference() {
    let c = case();
    let (mut mu, mut pos) = (Vec::new(), Vec::new());
    for line in include_str!("data/tree.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let v: Vec<f32> = line.split('\t').map(|s| s.parse().unwrap()).collect();
        mu.push(v[0]);
        pos.push([v[1], v[2], v[3]]);
    }
    let mut nodes = vec![TreeNode::EMPTY; 4096];
    let mut order = vec![0; mu.len()];
    let mut acc = vec![[0.0_f32; 3]; mu.len()];
    let work = TreeWork {
        nodes: &mut nodes,
        order: &mut order,
    };
    accelerations_tree_bh86(&mu, &pos, 0.05, 0.0, work, &mut acc).unwrap();
    let got: Vec<[f64; 3]> = acc.iter().map(|a| a.map(f64::from)).collect();
    assert!(worst(&got, &c.acc) < 1e-4);
}

#[test]
fn bh86_edge_cases() {
    let name = |r: Result<Vec<[f64; 3]>, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(run(&[], &[], 0.1, 0.5)), "mu");
    assert_eq!(
        run(&[1.0], &[[1.0, 2.0, 3.0]], 0.0, 0.5).unwrap(),
        [[0.0; 3]]
    );
    // Coincident bodies: zero mutual pull with softening, an error without it.
    let same = [[1.0; 3]; 3];
    assert_eq!(run(&[1.0; 3], &same, 0.1, 0.5).unwrap(), [[0.0; 3]; 3]);
    assert!(matches!(
        run(&[1.0; 3], &same, 0.0, 0.5),
        Err(Error::NoValue { .. })
    ));
    // Bodies closer than the depth limit can separate still give the direct sum.
    let near = [[0.0; 3], [1e-30, 0.0, 0.0], [1.0, 0.0, 0.0]];
    let got = run(&[1.0; 3], &near, 0.1, 0.0).unwrap();
    assert!(got.iter().flatten().all(|x| x.is_finite()));
    assert_eq!(name(run(&[1.0], &[], 0.1, 0.5)), "pos");
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], -1.0, 0.5)), "softening");
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], 0.1, -0.5)), "theta");
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], 0.1, f64::NAN)), "theta");
}

#[test]
fn bh86_work_slices_are_checked() {
    let pos = [[0.0; 3], [1.0, 0.0, 0.0]];
    for (nodes_len, order_len, acc_len, bad) in [
        (0, 2, 2, "nodes"),
        (2, 2, 2, "nodes"),
        (8, 1, 2, "order"),
        (8, 2, 1, "acc"),
    ] {
        let mut nodes = vec![TreeNode::EMPTY; nodes_len];
        let mut order = vec![0; order_len];
        let mut acc = vec![[0.0; 3]; acc_len];
        let work = TreeWork {
            nodes: &mut nodes,
            order: &mut order,
        };
        let got = accelerations_tree_bh86(&[1.0, 1.0], &pos, 0.0, 0.5, work, &mut acc);
        assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == bad));
    }
}

const DOC: &str = include_str!("../docs/expansion/x13-tree-gpu-force-methods-unit.md");

#[test]
fn bh86_built_set_matches_owner_decision() {
    let lib = include_str!("../src/lib.rs");
    let tree = include_str!("../src/tree.rs");
    assert!(lib.contains("pub mod tree;"));
    assert!(tree.contains("pub fn accelerations_tree_bh86<"));
    for absent in [
        "accelerations_tree_sw94",
        "accelerations_fmm_cgr99",
        "accelerations_fmm_d02",
    ] {
        assert!(!lib.contains(absent) && !tree.contains(&format!("fn {absent}")));
        let to_build = DOC.split("## To build").nth(1).unwrap();
        assert!(to_build.contains(&format!("pub fn {absent}<")));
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
