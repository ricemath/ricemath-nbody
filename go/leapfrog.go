package nbody

func checkLeapfrog[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T) error {
	return firstInputError(checkMu(mu), checkVectors("pos", pos, len(mu)), checkVectors("vel", vel, len(mu)), checkLen("acc", len(acc), len(mu)), checkSoftening(softening), checkFinite("dt", dt))
}

// LeapfrogKdk advances v+=dt*a/2, x+=dt*v, a=a(x), v+=dt*a/2 per step.
// mu uses L^3/t^2, pos and softening L, vel L/t, acc L/t^2, dt t.
// InvalidInputError checks mu, pos, vel, acc length, softening, dt in order.
// NoValueError from a force can leave partial state; initial force runs even at zero steps.
func LeapfrogKdk[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	if err := checkLeapfrog(mu, pos, vel, acc, softening, dt); err != nil {
		return err
	}
	half := dt * T(0.5)
	if err := Accelerations(mu, pos, softening, acc); err != nil {
		return err
	}
	for range steps {
		Kick(vel, acc, half)
		Drift(pos, vel, dt)
		if err := Accelerations(mu, pos, softening, acc); err != nil {
			return err
		}
		Kick(vel, acc, half)
	}
	return nil
}

// LeapfrogDkd advances x+=dt*v/2, a=a(x), v+=dt*a, x+=dt*v/2 per step.
// Units and errors follow LeapfrogKdk. Zero steps only validates inputs;
// acc holds the last midpoint force. Negative dt reverses time.
func LeapfrogDkd[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	if err := checkLeapfrog(mu, pos, vel, acc, softening, dt); err != nil {
		return err
	}
	half := dt * T(0.5)
	for range steps {
		Drift(pos, vel, half)
		if err := Accelerations(mu, pos, softening, acc); err != nil {
			return err
		}
		Kick(vel, acc, dt)
		Drift(pos, vel, half)
	}
	return nil
}

// LeapfrogKdkCompensated uses KDK with Kahan updates: y=h*rate-c,
// s=x+y, c=(s-x)-y, x=s. Units and force errors follow LeapfrogKdk.
// InvalidInputError checks the usual inputs, then pos_c and vel_c lengths and finiteness.
// Initialize posC and velC to zero and retain them across calls. Zero steps evaluates force.
func LeapfrogKdkCompensated[T Float](mu []T, pos, vel, acc, posC, velC [][3]T, softening, dt T, steps uint32) error {
	if err := checkLeapfrog(mu, pos, vel, acc, softening, dt); err != nil {
		return err
	}
	if err := checkVectors("pos_c", posC, len(mu)); err != nil {
		return err
	}
	if err := checkVectors("vel_c", velC, len(mu)); err != nil {
		return err
	}
	half := dt * T(0.5)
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
}

func compensatedUpdate[T Float](values, rates, corrections [][3]T, h T) {
	for i := range values {
		for j, x := range values[i] {
			y := T(h*rates[i][j]) - corrections[i][j]
			s := x + y
			corrections[i][j] = (s - x) - y
			values[i][j] = s
		}
	}
}

// All checks are pure; return the first error in argument order.
func firstInputError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}
