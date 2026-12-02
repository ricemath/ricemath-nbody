//! Pair elements: generated O/X replay and independent orbital properties.
use ricemath_nbody::jacobi::kepler_drift;
use ricemath_nbody::timescales::{min_pair_period, pair_eccentricity, pair_semi_major_axis};
use ricemath_nbody::vector::scale;
use ricemath_nbody::{Error, Float};

fn vectors<T: Float>(text: &str) -> Vec<[T; 3]> {
    text.split(
