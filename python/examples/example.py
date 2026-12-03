"""Print the lines of the C example `capi/examples/example.c` through the Python package."""

import sys

import ricemath_nbody as nb

KINDS = {1: "invalid_input", 2: "no_value", 3: "null_pointer", 4: "panic"}


def main() -> None:
    """Run the same calls as the C example and write the same lines."""
    mu = [0.6, 0.4]
    pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
    vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
    acc = [[0.0] * 3, [0.0] * 3]
    initial = nb.energy(mu, pos, vel, 0.0)
    sys.stdout.write(f"energy {initial:.15g}\n")
    a = nb.angular_momentum(mu, pos, vel)
    sys.stdout.write(f"angular_momentum {a[0]:.15g} {a[1]:.15g} {a[2]:.15g}\n")
    sys.stdout.write(f"min_free_fall_time {nb.min_free_fall_time(mu, pos):.15g}\n")
    nb.yoshida4(mu, pos, vel, acc, 0.0, 0.01, 100)
    energy = nb.energy(mu, pos, vel, 0.0)
    change = (energy - initial) / initial
    sys.stdout.write(f"energy_after {energy:.15g} relative_change {change:.3e}\n")
    i, j, distance = nb.closest_pair(pos)
    sys.stdout.write(f"closest_pair {i} {j} {distance:.15g}\n")
    energy_f32 = nb.energy_f32(
        [0.6, 0.4], [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]], [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]], 0.0
    )
    sys.stdout.write(f"energy_f32 {energy_f32:.6g}\n")
    try:
        nb.hill_radius(1.0, 1.0, 0.4, 0.6)
    except nb.NbodyError as error:
        kind = error.status & 255
        sys.stdout.write(
            f"hill_radius code {error.status} kind {kind} {KINDS[kind]} "
            f"input {error.position} field {error.detail.field.decode()}\n"
        )


main()
