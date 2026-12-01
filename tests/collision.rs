//! Collision time and pair merger fixture checks.
use ricemath_nbody::encounter::{linear_collision_time, merge_pair};
use ricemath_nbody::{Error, Float};

fn replay<T: Float>(text: &str) {
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function\t"))
    {
        let mut fields = line.split('\t');
        let function = fields.next().unwrap();
        if function != "linear_collision_time" {
            continue;
        }
        let _case = fields.next().unwrap();
        let args: Vec<T> = fields
            .next()
            .unwrap()
            .split(',')
            .map(|s| T::from_f64(s.parse::<f64>().unwrap()))
            .collect();
        let _error = fields.next().unwrap();
        let expected = fields.next().unwrap();
        let [
            r1x,
            r1y,
            r1z,
            v1x,
            v1y,
            v1z,
            r2x,
            r2y,
            r2z,
            v2x,
            v2y,
            v2z,
            radius,
            dt,
        ] = <[T; 14]>::try_from(args).unwrap();
        let got = linear_collision_time(
            [r1x, r1y, r1z],
            [v1x, v1y, v1z],
            [r2x, r2y, r2z],
            [v2x, v2y, v2z],
            radius,
            dt,
        )
        .unwrap();
        if expected == "none" {
            assert_eq!(got, None);
        } else {
            let val = got.unwrap().to_f64();
            let oracle = expected.parse::<f64>().unwrap();
            assert!((val - oracle).abs() <= 4.0 * T::EPSILON.to_f64() * oracle.abs().max(1.0));
        }
    }
}

#[test]
fn collision_fixtures() {
    replay::<f64>(include_str!("data/collision.tsv"));
    replay::<f32>(include_str!("data/collision_f32.tsv"));
}

#[test]
fn collision_and_merger_properties() {
    let t = linear_collision_time(
        [0.0_f64; 3],
        [0.0; 3],
        [2.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        1.0,
        3.0,
    )
    .unwrap()
    .unwrap();
    assert!(((1.0 - t).abs()) < 1e-14);
    let (m, r, v) = merge_pair(
        2.0_f64,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        3.0,
        [5.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
    )
    .unwrap();
    let (ms, rs, vs) = merge_pair(
        3.0_f64,
        [5.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        2.0,
        [0.0; 3],
        [1.0, 0.0, 0.0],
    )
    .unwrap();
    assert_eq!(m.to_bits(), ms.to_bits());
    assert_eq!(r, rs);
    assert_eq!(v, vs);
    assert_eq!(m * v[0], 2.0 * 1.0 + 3.0 * 0.0);
    assert!(matches!(
        merge_pair(0.0, [0.0; 3], [0.0; 3], 0.0, [0.0; 3], [0.0; 3]),
        Err(Error::NoValue { .. })
    ));
}
