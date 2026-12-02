//! Suzuki compositions: generated O/X replay and independent properties.

use ricemath_nbody::composition::{suzuki4, suzuki6};
use ricemath_nbody::{Error, Float};

type Step<T = f64> =
    fn(&[T], &mut [[T; 3]], &mut [[T; 3]], &mut [[T; 3]], T, T, u32) -> Result<(), Error>;

#[test]
fn weights_sum_to_one() -> Result<(), Error> {
    for step in [suzuki4::<f64>, suzuki6::<f64>] {
        let (mut p, mut v, mut a) = ([[0.0; 3]], [[1.0; 3]], [[0.0; 3]]);
        step(&[1.0], &mut p, &mut v, &mut a, 0.0, 1.0, 1)?;
        for x in p.iter().flatten() {
            assert!((x - 1.0).abs() <= 4.0 * f64::EPSILON);
        }
    }
    Ok(())
}
