//! Tiled all-pairs field. Reference: the mpmath 60-digit direct pair sum of
//! `tools/oracle/gen_tree.py` (`tests/data/tree.tsv`), independent of the crate.

use ricemath_nbody::Error;
use ricemath_nbody::gravity::accelerations;
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;

type Acc = Result<Vec<[f64; 3]>, Error>;

fn run(mu: &[f64], pos: &[[f64; 3]], eps: f64, tile: usize) -> Acc {
    let mut acc = vec![[f64::NAN; 3]; mu.len()];
    accelerations_tiled_nhp07(mu, pos, eps, tile, &mut acc).map(|()| acc)
}

#[test]
fn nhp07_matches_reference_for_every_tile() {
    let rows: Vec<Vec<f64>> = include_str!("data/tree.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(|s| s.parse().unwrap()).collect())
        .collect();
    let mu: Vec<f64> = rows.iter().map(|v| v[0]).collect();
    let pos: Vec<[f64; 3]> = rows.iter().map(|v| [v[1], v[2], v[3]]).collect();
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    for tile in [1, 5, 16, 48, 1000] {
        let got = run(&mu, &pos, 0.05, tile).unwrap();
        for (g, row) in got.iter().zip(&rows) {
            let d = [g[0] - row[4], g[1] - row[5], g[2] - row[6]];
            assert!(norm(&d) / norm(&row[4..]) < 1e-12, "tile {tile}");
        }
    }
    // The crate's direct sum agrees too.
    let mut direct = vec![[0.0; 3]; mu.len()];
    accelerations(&mu, &pos, 0.05, &mut direct).unwrap();
    let got = run(&mu, &pos, 0.05, 7).unwrap();
    for (g, d) in got.iter().zip(&direct) {
        let diff = [g[0] - d[0], g[1] - d[1], g[2] - d[2]];
        assert!(norm(&diff) / norm(d) < 1e-12);
    }
}

#[test]
fn nhp07_edge_cases() {
    let name = |r: Acc| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(run(&[], &[], 0.1, 4)), "mu");
    assert_eq!(run(&[1.0], &[[1.0; 3]], 0.0, 4).unwrap(), [[0.0; 3]]);
    let same = [[1.0; 3]; 3];
    assert_eq!(run(&[1.0; 3], &same, 0.1, 2).unwrap(), [[0.0; 3]; 3]);
    assert!(matches!(
        run(&[1.0; 3], &same, 0.0, 2),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], 0.1, 0)), "tile");
    assert_eq!(name(run(&[1.0], &[], 0.1, 1)), "pos");
    assert_eq!(name(run(&[1.0], &[[0.0; 3]], -1.0, 1)), "softening");
    let mut short = [[0.0_f32; 3]; 1];
    let pos = [[0.0_f32; 3], [1.0, 0.0, 0.0]];
    let got = accelerations_tiled_nhp07(&[1.0, 1.0], &pos, 0.0, 1, &mut short);
    assert!(matches!(got, Err(Error::InvalidInput { name: "acc", .. })));
}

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
