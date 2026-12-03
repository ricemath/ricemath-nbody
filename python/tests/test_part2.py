"""Given the C library, all part-two functions expose both precisions."""

import pytest
import ricemath_nbody as nb

NAMES = ["momentum", "angular_momentum", "center_of_mass", "to_center_of_mass_frame", "moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor", "to_jacobi", "from_jacobi", "kepler_drift", "wisdom_holman", "leapfrog_kdk", "leapfrog_dkd", "leapfrog_kdk_compensated", "min_free_fall_time", "min_crossing_time", "hill_radius", "virial_ratio", "pair_semi_major_axis", "pair_eccentricity", "min_pair_period"]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_given_library_when_binding_requested_then_callable(name: str, suffix: str) -> None:
    """Each named function has a callable for each precision."""
    assert callable(getattr(nb, name + suffix))
