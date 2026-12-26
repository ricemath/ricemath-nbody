package nbody

import "errors"

func checkLeapfrog[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T) error {
	return firstInputError(checkMu(mu), checkVectors("pos", pos, len(mu)), checkVectors("vel", vel, len(mu)), checkLen("acc", len(acc), len(mu)), checkSoftening(softening), checkFinite("dt", dt))
}

// LeapfrogKdk advances v+=dt*a/2, x+=dt*v, a=a(x), v+=dt*a/2 per step.
// mu uses L^3/t^2, pos and softening L, vel L/t, acc L/t^2, dt t.
// InvalidInputError checks arguments in order; NoValueError (also an overflow of a valid input) leaves pos, vel and acc unchanged. Initial force runs at zero steps.
func LeapfrogKdk[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	if err := checkLeapfrog(mu, pos, vel, acc, softening, dt); err != nil {
		return err
	}
	return runKdk(mu, pos, vel, acc, nil, nil, softening, dt, steps)
}

// LeapfrogDkd advances x+=dt*v/2, a=a(x), v+=dt*a, x+=dt*v/2 per step.
// Units/errors follow LeapfrogKdk; zero steps only validates. acc holds the last midpoint force; negative dt reverses time.
func LeapfrogDkd[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	if err := checkLeapfrog(mu, pos, vel, acc, softening, dt); err != nil {
		return err
	}
	half := dt * T(0.5)
	return guarded([][][3]T{pos, vel, acc}, func() error {
		for range steps {
			Drift(pos, vel, half)
			if err := Accelerations(mu, pos, softening, acc); err != nil {
				return err
			}
			Kick(vel, acc, dt)
			Drift(pos, vel, half)
		}
		return nil
	})
}

// guarded runs one integration. An overflow of a valid input (an input error from the checks of
// the forces after a step, or a nonfinite pos or vel at the end) is NoValueError, and every part
// goes back to its saved text, so a failed call changes nothing. parts[0] is pos, parts[1] is vel.
func guarded[T Float](parts [][][3]T, run func() error) error {
	saved := make([][][3]T, len(parts))
	for i, p := range parts {
		saved[i] = append([][3]T(nil), p...)
	}
	err := run()
	if errors.Is(err, ErrInvalidInput) {
		err = &NoValueError{"a step overflowed the range of the type"}
	}
	if err == nil {
		for _, p := range parts[:2] {
			for _, v := range p {
				if !isFinite(v[0]) || !isFinite(v[1]) || !isFinite(v[2]) {
					err = &NoValueError{"a step overflowed the range of the type"}
				}
			}
		}
	}
	if err != nil {
		for i, p := range parts {
			copy(p, saved[i])
		}
	}
	return err
}

// LeapfrogKdkCompensated uses KDK with Kahan updates: y=h*rate-c, s=x+y, c=(s-x)-y, x=s. Units/errors follow LeapfrogKdk.
// InvalidInputError checks the usual inputs, then pos_c and vel_c lengths and finiteness.
// Initialize posC and velC to zero and retain them across calls. Zero steps evaluates force.
func LeapfrogKdkCompensated[T Float](mu []T, pos, vel, acc, posC, velC [][3]T, softening, dt T, steps uint32) error {
	if err := firstInputError(checkLeapfrog(mu, pos, vel, acc, softening, dt), checkVectors("pos_c", posC, len(mu)), checkVectors("vel_c", velC, len(mu))); err != nil {
		return err
	}
	return runKdk(mu, pos, vel, acc, posC, velC, softening, dt, steps)
}

func runKdk[T Float](mu []T, pos, vel, acc, posC, velC [][3]T, softening, dt T, steps uint32) error {
	half := dt * T(0.5)
	return guarded([][][3]T{pos, vel, acc, posC, velC}, func() error {
		if err := Accelerations(mu, pos, softening, acc); err != nil {
			return err
		}
		for range steps {
			compensatedUpdate(vel, acc, velC, half)
			compensatedUpdate(pos, vel, posC, dt)
			if err := Accelerations(mu, pos, softening, acc); err != nil {
				return err
			}
			compensatedUpdate(vel, acc, velC, half)
		}
		return nil
	})
}

func compensatedUpdate[T Float](values, rates, corrections [][3]T, h T) {
	if corrections == nil {
		Kick(values, rates, h)
		return
	}
	for i := range values {
		for j, x := range values[i] {
			y := T(h*rates[i][j]) - corrections[i][j]
			s := x + y
			corrections[i][j] = (s - x) - y
			values[i][j] = s
		}
	}
}

func firstInputError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}
