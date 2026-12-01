//! Compensated KDK regression and property tests.

use ricemath_nbody::leapfrog::leapfrog_kdk_compensated;

#[test]
fn free_motion() -> Result<(), ricemath_nbody::Error> {
    let mut pos = [[0.0_f64; 3]];
    let mut vel = [[1.0, 0.0, 0.0]];
    leapfrog_kdk_compensated(
        &[1.0], &mut pos, &mut vel, &mut [[0.0; 3]],
        &mut [[0.0; 3]], &mut [[0.0; 3]], 0.0, 0.5, 2,
    )?;
    assert_eq!(pos[0][0].to_bits(), 1.0_f64.to_bits());
    Ok(())
}
