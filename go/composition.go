package nbody

// Each flattened weight is rounded once from its mathematical value to f64,
// then rounded to T before any arithmetic. Inner DKD drifts are merged.
func compose[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32, weights []float64) error {
	if err := checkMu(mu); err != nil {
		return err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return err
	}
	if err := checkVectors("vel", vel, len(mu)); err != nil {
		return err
	}
	if err := checkLen("acc", len(acc), len(mu)); err != nil {
		return err
	}
	if err := checkSoftening(softening); err != nil {
		return err
	}
	if err := checkFinite("dt", dt); err != nil {
		return err
	}
	if dt == 0 || steps == 0 {
		return nil
	}
	for range steps {
		Drift(pos, vel, T(T(weights[0])*0.5)*dt)
		for k, w64 := range weights {
			w := T(w64)
			if err := Accelerations(mu, pos, softening, acc); err != nil {
				return err
			}
			Kick(vel, acc, w*dt)
			h := T(w*0.5) * dt
			if k+1 < len(weights) {
				h = T(T(w+T(weights[k+1]))*0.5) * dt
			}
			Drift(pos, vel, h)
		}
	}
	return nil
}

// Yoshida4 advances steps*dt with the order-4 DKD triple jump,
// w1=1/(2-2^(1/3)), w0=-2^(1/3)*w1, using three force evaluations.
// mu uses L^3/t^2, pos and softening L, vel L/t, acc L/t^2, dt t.
// InvalidInputError checks mu, pos, vel, acc length, softening, dt in order;
// NoValueError from a force may leave partially advanced state and scratch.
// Zero dt or steps only validates inputs; negative dt runs backward.
func Yoshida4[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	weights := [...]float64{1.3512071919596575, -1.7024143839193153, 1.3512071919596575}
	return compose(mu, pos, vel, acc, softening, dt, steps, weights[:])
}

// TripleJump6 applies the order-6 triple jump of Yoshida4 with
// w1=1/(2-2^(1/5)), w0=-2^(1/5)*w1, using nine force evaluations.
// Units, validation order, zero steps and partial-update errors follow Yoshida4:
// mu L^3/t^2, pos/softening L, vel L/t, acc L/t^2, dt t;
// InvalidInputError for invalid inputs and NoValueError for failed forces.
func TripleJump6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	weights := [...]float64{
		1.587224927722243, -1.9997780973551225, 1.587224927722243,
		-1.8232426634848282, 2.29714181079093, -1.8232426634848282,
		1.587224927722243, -1.9997780973551225, 1.587224927722243,
	}
	return compose(mu, pos, vel, acc, softening, dt, steps, weights[:])
}

// TripleJump8 applies the order-8 triple jump of TripleJump6 with
// w1=1/(2-2^(1/7)), w0=-2^(1/7)*w1, using 27 force evaluations.
// Units, validation order, zero steps and partial-update errors follow Yoshida4:
// mu L^3/t^2, pos/softening L, vel L/t, acc L/t^2, dt t;
// InvalidInputError for invalid inputs and NoValueError for failed forces.
func TripleJump8[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	weights := [...]float64{
		1.7716333851955361, -2.232118194704368, 1.7716333851955361,
		-2.0350723552319407, 2.564030498415859, -2.0350723552319407,
		1.7716333851955361, -2.232118194704368, 1.7716333851955361,
		-1.9560418426688293, 2.4644582920536138, -1.9560418426688293,
		2.2469020469790535, -2.8309191860407887, 2.2469020469790535,
		-1.9560418426688293, 2.4644582920536138, -1.9560418426688293,
		1.7716333851955361, -2.232118194704368, 1.7716333851955361,
		-2.0350723552319407, 2.564030498415859, -2.0350723552319407,
		1.7716333851955361, -2.232118194704368, 1.7716333851955361,
	}
	return compose(mu, pos, vel, acc, softening, dt, steps, weights[:])
}

// Suzuki4 composes five DKD steps with weights (p,p,1-4p,p,p),
// p=1/(4-4^(1/3)), to advance at order 4 using five force evaluations.
// Units, validation order, zero steps and partial-update errors follow Yoshida4:
// mu L^3/t^2, pos/softening L, vel L/t, acc L/t^2, dt t;
// InvalidInputError for invalid inputs and NoValueError for failed forces.
func Suzuki4[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	const p = 0.4144907717943757
	weights := [...]float64{p, p, -0.657963087177503, p, p}
	return compose(mu, pos, vel, acc, softening, dt, steps, weights[:])
}

// Suzuki6 composes Suzuki4 with weights (p,p,1-4p,p,p),
// p=1/(4-4^(1/5)), to advance at order 6 using 25 force evaluations.
// Units, validation order, zero steps and partial-update errors follow Yoshida4:
// mu L^3/t^2, pos/softening L, vel L/t, acc L/t^2, dt t;
// InvalidInputError for invalid inputs and NoValueError for failed forces.
func Suzuki6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	const (
		a = 0.15463234286727187
		b = -0.2454635437358147
		c = -0.20403859967471177
		d = 0.3238910877657558
	)
	weights := [...]float64{a, a, b, a, a, a, a, b, a, a, c, c, d, c, c, a, a, b, a, a, a, a, b, a, a}
	return compose(mu, pos, vel, acc, softening, dt, steps, weights[:])
}
