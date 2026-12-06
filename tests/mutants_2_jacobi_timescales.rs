//! Observable boundary checks accompanying the four equivalent-mutation proofs.

use ricemath_nbody::jacobi::kepler_drift;
use ricemath_nbody::{Error, Float, min_crossing_time};

fn crossing_boundaries<T: Float>() {
    let origin = [T::ZERO; 3];
    let unit = [T::ONE, T::ZERO, T::ZERO];
    let two = [T::TWO, T::ZERO, T::ZERO];
    // Exact straight-line motion: separation two, relative speed one, time two.
    for (pos, vel) in [
        ([origin, two], [origin, unit]),
        ([two, origin], [unit, origin]),
    ] {
        assert_eq!(
            min_crossing_time(&pos, &vel).unwrap().to_f64().to_bits(),
            2.0_f64.to_bits()
        );
    }
    // A self-pair never supplies a time, even at a nonzero position or velocity.
    assert_eq!(
        min_crossing_time(&[two], &[unit]),
        Err(Error::NoValue {
            reason: "no pair has positive squared relative speed"
        })
    );
    assert_eq!(
        min_crossing_time(&[origin, two], &[unit, unit]),
        Err(Error::NoValue {
            reason: "no pair has positive squared relative speed"
        })
    );
    assert_eq!(
        min_crossing_time(&[two, two], &[origin, unit])
            .unwrap()
            .to_f64()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

/// Given exact pair motion and degenerate pairs, when screened, then only moving pairs count.
#[test]
fn crossing_self_pairs_and_zero_separation_f64() {
    crossing_boundaries::<f64>();
}

/// Given the same boundaries in f32, when screened, then the exact times and errors agree.
#[test]
fn crossing_self_pairs_and_zero_separation_f32() {
    crossing_boundaries::<f32>();
}

/// Given finite input with an overflowing Newton seed, when drifting, then convergence fails.
#[test]
fn overflowing_kepler_seed_keeps_the_convergence_error() {
    let expected = Err(Error::NoValue {
        reason: "the universal Kepler iteration did not converge",
    });
    for dt in [f64::MAX, -f64::MAX] {
        assert_eq!(kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0; 3], dt), expected);
    }
    let expected = Err(Error::NoValue {
        reason: "the universal Kepler iteration did not converge",
    });
    for dt in [f32::MAX, -f32::MAX] {
        assert_eq!(kepler_drift(1.0, [1.0, 0.0, 0.0], [0.0; 3], dt), expected);
    }
}

/// Given a radius whose square underflows, when drifting, then a finite state is not returned.
#[test]
fn underflowed_kepler_radius_is_rejected() {
    assert!(matches!(
        kepler_drift(1.0_f64, [f64::MIN_POSITIVE, 0.0, 0.0], [0.0; 3], 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        kepler_drift(1.0_f32, [f32::MIN_POSITIVE, 0.0, 0.0], [0.0; 3], 1.0),
        Err(Error::NoValue { .. })
    ));
}
