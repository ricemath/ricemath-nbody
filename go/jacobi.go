package nbody

func checkJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error {
	if err := checkMu(mu); err != nil {
		return err
	}
	if mu[0] <= 0 {
		return &InvalidInputError{"mu", "the first value must be above 0"}
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return err
	}
	if err := checkVectors("vel", vel, len(mu)); err != nil {
		return err
	}
	if err := checkLen("out_pos", len(outPos), len(mu)); err != nil {
		return err
	}
	return checkLen("out_vel", len(outVel), len(mu))
}

func jacobiResult[T Float](mass T, out [][3]T) error {
	if !isFinite(mass) {
		return &NoValueError{"the coordinate transform exceeds the range of the type"}
	}
	for _, v := range out {
		for _, x := range v {
			if !isFinite(x) {
				return &NoValueError{"the coordinate transform exceeds the range of the type"}
			}
		}
	}
	return nil
}

func jacobiForward[T Float](mu []T, x, out [][3]T) error {
	mass, sum := mu[0], Scale(mu[0], x[0])
	for k := 1; k < len(mu); k++ {
		for c := range 3 {
			out[k][c] = x[k][c] - sum[c]/mass
		}
		sum = Add(sum, Scale(mu[k], x[k]))
		mass += mu[k]
	}
	for c := range 3 {
		out[0][c] = sum[c] / mass
	}
	return jacobiResult(mass, out)
}

func jacobiInverse[T Float](mu []T, x, out [][3]T) error {
	mass, sum := mu[0], [3]T{}
	for k := 1; k < len(mu); k++ {
		mass += mu[k]
		sum = Add(sum, Scale(mu[k]/mass, x[k]))
	}
	totalMass, big := mass, Sub(x[0], sum)
	out[0], mass = big, mu[0]
	for k := 1; k < len(mu); k++ {
		out[k] = Add(x[k], big)
		mass += mu[k]
		big = Add(big, Scale(mu[k]/mass, x[k]))
	}
	return jacobiResult(totalMass, out)
}

// ToJacobi writes rho_k=x_k-sum_(j<k)(mu_j*x_j)/M_(k-1), and rho_0=sum(mu*x)/M.
// mu=G*m uses L^3/t^2; positions use L and velocities L/t, retained by outputs.
// InvalidInputError checks mu (including positive first mass), pos, vel, out_pos,
// out_vel in order. NoValueError denotes nonfinite arithmetic; outputs may be partial.
// Inputs and outputs must use separate storage; output contents are ignored.
func ToJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error {
	if err := checkJacobi(mu, pos, vel, outPos, outVel); err != nil {
		return err
	}
	if err := jacobiForward(mu, pos, outPos); err != nil {
		return err
	}
	return jacobiForward(mu, vel, outVel)
}

// FromJacobi recovers x using R_k=R_(k-1)+(mu_k/M_k)*rho_k in body order.
// mu=G*m uses L^3/t^2; positions use L and velocities L/t, retained by outputs.
// InvalidInputError checks mu (including positive first mass), pos, vel, out_pos,
// out_vel in order. NoValueError denotes nonfinite arithmetic; outputs may be partial.
// Inputs and outputs must use separate storage; output contents are ignored.
func FromJacobi[T Float](mu []T, pos, vel, outPos, outVel [][3]T) error {
	if err := checkJacobi(mu, pos, vel, outPos, outVel); err != nil {
		return err
	}
	if err := jacobiInverse(mu, pos, outPos); err != nil {
		return err
	}
	return jacobiInverse(mu, vel, outVel)
}

func stumpff[T Float](z T) (T, T) {
	if abs(z) < T(0.1) {
		c, s := T(0.5), T(1)/T(6)
		dc, ds := c, s
		for k := 1; k <= 12; k++ {
			dc = -dc * z / T((2*k+1)*(2*k+2))
			ds = -ds * z / T((2*k+2)*(2*k+3))
			c, s = c+dc, s+ds
		}
		return c, s
	}
	if z > 0 {
		q := sqrt(z)
		return (1 - cos(q)) / z, (q - sin(q)) / (q * z)
	}
	q := sqrt(-z)
	return (1 - cosh(q)) / z, (sinh(q) - q) / (q * (-z))
}

func universalAnomaly[T Float](r0, radial, rootGM, alpha, dt T) (T, error) {
	chi := rootGM * dt / r0
	if alpha > 0 {
		chi = rootGM * alpha * dt
	}
	for range 50 {
		z := alpha * chi * chi
		c, s := stumpff(z)
		a, b := r0*radial/rootGM, T(1)-T(alpha*r0)
		residual := T(T(T(a*chi*chi*c)+T(b*chi*chi*chi*s))+T(r0*chi)) - T(rootGM*dt)
		derivative := T(T(a*chi*T(1-T(z*s)))+T(b*chi*chi*c)) + r0
		delta := residual / derivative
		chi -= delta
		if !isFinite(chi) || !isFinite(delta) {
			break
		}
		if abs(delta) <= T(4)*epsilon[T]()*abs(chi) {
			return chi, nil
		}
	}
	return 0, &NoValueError{"the universal Kepler iteration did not converge"}
}

func checkKepler[T Float](gm T, pos, vel [3]T, dt T) error {
	if err := checkFinite("gm", gm); err != nil {
		return err
	}
	if gm <= 0 {
		return &InvalidInputError{"gm", "must be above 0"}
	}
	if err := checkVectors("pos", [][3]T{pos}, 1); err != nil {
		return err
	}
	if pos == [3]T{} {
		return &InvalidInputError{"pos", "must be nonzero"}
	}
	if err := checkVectors("vel", [][3]T{vel}, 1); err != nil {
		return err
	}
	return checkFinite("dt", dt)
}

// KeplerDrift advances relative [position,velocity] by universal-variable f,g functions:
// r=f*r0+g*v0, v=fd*r0+gd*v0. gm uses L^3/t^2, pos L, vel L/t and signed dt t.
// InvalidInputError checks positive finite gm, finite nonzero pos, finite vel, then dt.
// NoValueError denotes failure of 50 Newton updates or nonfinite arithmetic/results.
// Zero dt preserves input bits after validation. Stumpff uses a series for |z|<0.1.
func KeplerDrift[T Float](gm T, pos, vel [3]T, dt T) ([2][3]T, error) {
	if err := checkKepler(gm, pos, vel, dt); err != nil {
		return [2][3]T{}, err
	}
	if dt == 0 {
		return [2][3]T{pos, vel}, nil
	}
	r0, rootGM := Norm(pos), sqrt(gm)
	radial := Dot(pos, vel) / r0
	alpha := T(2)/r0 - Dot(vel, vel)/gm
	chi, err := universalAnomaly(r0, radial, rootGM, alpha, dt)
	if err != nil {
		return [2][3]T{}, err
	}
	c, s := stumpff(alpha * chi * chi)
	f, g := T(1)-chi*chi*c/r0, dt-chi*chi*chi*s/rootGM
	nextPos := Add(Scale(f, pos), Scale(g, vel))
	r := Norm(nextPos)
	fd := rootGM / (r * r0) * T(T(alpha*chi*chi*chi*s)-chi)
	gd := T(1) - chi*chi*c/r
	result := [2][3]T{nextPos, Add(Scale(fd, pos), Scale(gd, vel))}
	if r > 0 && jacobiResult(r, result[:]) == nil {
		return result, nil
	}
	return [2][3]T{}, &NoValueError{"the Kepler drift exceeds the range of the type"}
}

func perturbation[T Float](mu []T, pos, work, acc, jpos, jvel [][3]T, h T) error {
	if err := jacobiInverse(mu, jpos, pos); err != nil {
		return err
	}
	if err := Accelerations(mu, pos, 0, acc); err != nil {
		return err
	}
	if err := jacobiForward(mu, acc, work); err != nil {
		return err
	}
	central, mass := mu[0], mu[0]
	for k := 1; k < len(mu); k++ {
		previous := mass
		mass += mu[k]
		gm := central * mass / previous
		radius := Norm(jpos[k])
		work[k] = Add(work[k], Scale(gm/(radius*radius*radius), jpos[k]))
		jvel[k] = Add(jvel[k], Scale(h, work[k]))
	}
	return jacobiResult(mass, work)
}

func checkWisdom[T Float](mu []T, pos, vel, acc, jpos, jvel [][3]T, dt T) error {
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
	if err := checkFinite("dt", dt); err != nil {
		return err
	}
	if err := checkLen("jpos", len(jpos), len(mu)); err != nil {
		return err
	}
	if err := checkLen("jvel", len(jvel), len(mu)); err != nil {
		return err
	}
	return inputError("mu", "the first value must be above 0", mu[0] <= 0)
}

func wisdomDrift[T Float](mu []T, jpos, jvel [][3]T, dt T) error {
	mass := mu[0]
	for k := range mu {
		if k == 0 {
			jpos[k] = Add(jpos[k], Scale(dt, jvel[k]))
			continue
		}
		previous := mass
		mass += mu[k]
		state, err := KeplerDrift(mu[0]*mass/previous, jpos[k], jvel[k], dt)
		if err != nil {
			return err
		}
		jpos[k], jvel[k] = state[0], state[1]
	}
	return nil
}

// WisdomHolman advances steps*dt with Jacobi perturbation kick, Kepler drift, kick.
// Body i uses gm=mu[0]*M_i/M_(i-1); coordinate zero drifts linearly.
// mu uses L^3/t^2, pos/jpos L, vel/jvel L/t, acc L/t^2 and dt t; no softening.
// InvalidInputError checks mu, pos, vel, acc length, dt, jpos/jvel lengths, then
// positive central mass. Initial validation leaves state untouched. NoValueError
// covers inner failures and may leave partial state. Zero time/steps checks forces
// and preserves pos/vel. Scratch contents are ignored; all slices need separate storage.
func WisdomHolman[T Float](mu []T, pos, vel, acc, jpos, jvel [][3]T, dt T, steps uint32) error {
	if err := checkWisdom(mu, pos, vel, acc, jpos, jvel, dt); err != nil {
		return err
	}
	inner := &NoValueError{"Wisdom-Holman inner evaluation failed"}
	if err := Accelerations(mu, pos, 0, acc); err != nil {
		return inner
	}
	if steps == 0 || dt == 0 {
		return nil
	}
	if err := ToJacobi(mu, pos, vel, jpos, jvel); err != nil {
		return inner
	}
	for range steps {
		if err := perturbation(mu, pos, vel, acc, jpos, jvel, dt*0.5); err != nil {
			return inner
		}
		if err := wisdomDrift(mu, jpos, jvel, dt); err != nil {
			return inner
		}
		if err := perturbation(mu, pos, vel, acc, jpos, jvel, dt*0.5); err != nil {
			return inner
		}
		mass := mu[0]
		for _, m := range mu[1:] {
			mass += m
		}
		if err := jacobiResult(mass, jvel); err != nil {
			return err
		}
	}
	if err := FromJacobi(mu, jpos, jvel, pos, vel); err != nil {
		return inner
	}
	return nil
}
