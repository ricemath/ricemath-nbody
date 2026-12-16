//! `accelerations_tiled_nhp07` against the mpmath direct sum of `tests/data/gravity_tiled.tsv`
//! (made by `tools/oracle/gen_gravity_tiled.py`, 60 digits), and its edge cases.

use ricemath_nbody::{Error, Float, accelerations, accelerations_tiled_nhp07};

const DATA: &str = include_str!("data/gravity_tiled.tsv");

/// The rows of each case, in file order: the numbers after the case column.
fn cases() -> Vec<Vec<Vec<f64>>> {
    let mut out: Vec<Vec<Vec<f64>>> = Vec::new();
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<f64> = line.split('\t').map(|x| x.parse().unwrap()).collect();
        if line.split('\t').next() == Some(out.len().to_string().as_str()) {
            out.push(Vec::new());
        }
        out.last_mut().unwrap().push(v[1..].to_vec());
    }
    out
}

/// Given each reference case and several tile sizes, the result is within `(n + 8) eps` times
/// the sum of the term lengths of the mpmath value, and no tile size changes a value.
fn matches_reference<T: Float + Into<f64>>(of: fn(f64) -> T, eps: f64) {
    let all = cases();
    assert_eq!(all.len(), 6);
    for rows in all {
        let n = rows.len();
        let softening = of(rows[0][1]);
        let mu: Vec<T> = rows.iter().map(|r| of(r[2])).collect();
        let pos: Vec<[T; 3]> = rows
            .iter()
            .map(|r| [of(r[3]), of(r[4]), of(r[5])])
            .collect();
        let mut first = vec![[T::ZERO; 3]; n];
        accelerations_tiled_nhp07(&mu, &pos, softening, 1, &mut first).unwrap();
        for tile in [1, 2, 3, n, usize::MAX] {
            let mut acc = vec![[of(7.0); 3]; n];
            accelerations_tiled_nhp07(&mu, &pos, softening, tile, &mut acc).unwrap();
            assert_eq!(acc, first, "tile {tile}");
        }
        for (a, r) in first.iter().zip(&rows) {
            let bound = f64::from(u32::try_from(n).unwrap() + 8) * eps * r[9];
            for c in 0..3 {
                let err = (a[c].into() - r[6 + c]).abs();
                assert!(err <= bound, "n {n}: error {err} above {bound}");
            }
        }
    }
}

#[test]
fn matches_mpmath_direct_sum_f64() {
    matches_reference::<f64>(|x| x, f64::EPSILON);
}

#[test]
fn matches_mpmath_direct_sum_f32() {
    // The inputs are dyadic values with few digits: their decimal text is exact in `f32`.
    let of = |x: f64| x.to_string().parse::<f32>().unwrap();
    matches_reference::<f32>(of, f64::from(f32::EPSILON));
}

#[test]
fn zero_bodies_are_invalid_input() {
    let r = accelerations_tiled_nhp07::<f64>(&[], &[], 0.0, 4, &mut []);
    assert!(matches!(r, Err(Error::InvalidInput { name: "mu", .. })));
}

#[test]
fn one_body_feels_no_force() {
    let mut acc = [[5.0_f64; 3]];
    accelerations_tiled_nhp07(&[1.0], &[[1.0, 2.0, 3.0]], 0.0, 4, &mut acc).unwrap();
    assert_eq!(acc, [[0.0; 3]]);
}

#[test]
fn coincident_bodies() {
    let mu = [1.0_f64, 2.0];
    let pos = [[1.0, 1.0, 1.0]; 2];
    let mut acc = [[5.0; 3]; 2];
    accelerations_tiled_nhp07(&mu, &pos, 0.5, 1, &mut acc).unwrap();
    assert_eq!(acc, [[0.0; 3]; 2]);
    let r = accelerations_tiled_nhp07(&mu, &pos, 0.0, 1, &mut acc);
    assert!(matches!(r, Err(Error::NoValue { .. })));
}

#[test]
fn overflow_is_no_value() {
    let pos = [[0.0_f64; 3], [1.0, 0.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    let r = accelerations_tiled_nhp07(&[f64::MAX; 2], &pos, 0.0, 2, &mut acc);
    assert_eq!(r, Ok(()));
    let near = [[0.0_f64; 3], [0.5, 0.0, 0.0]];
    let r = accelerations_tiled_nhp07(&[f64::MAX; 2], &near, 0.0, 2, &mut acc);
    assert!(matches!(r, Err(Error::NoValue { .. })));
}

/// The inputs are checked in argument order, with the names of the arguments.
#[test]
fn inputs_are_checked_in_argument_order() {
    let mu = [1.0_f64, 1.0];
    let pos = [[0.0; 3], [1.0, 0.0, 0.0]];
    let mut acc = [[0.0; 3]; 2];
    let mut short = [[0.0; 3]; 1];
    let name = |r: Result<(), Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    let f = accelerations_tiled_nhp07::<f64>;
    assert_eq!(name(f(&[-1.0, 1.0], &pos[..1], -1.0, 0, &mut short)), "mu");
    assert_eq!(name(f(&mu, &pos[..1], -1.0, 0, &mut short)), "pos");
    assert_eq!(name(f(&mu, &pos, -1.0, 0, &mut acc)), "softening");
    assert_eq!(name(f(&mu, &pos, 0.0, 0, &mut acc)), "tile");
    assert_eq!(name(f(&mu, &pos, 0.0, 1, &mut short)), "acc");
    // The direct sum of the crate agrees on the same system.
    let mut direct = [[0.0; 3]; 2];
    accelerations(&mu, &pos, 0.0, &mut direct).unwrap();
    f(&mu, &pos, 0.0, 1, &mut acc).unwrap();
    assert_eq!(acc, direct);
}
