package nbody

// softenedDistance2 evaluates |d|^2+eps^2 in the pair-sum operation order.
func softenedDistance2[T Float](d [3]T, e2 T) (T, error) {
	d2 := Dot(d, d) + e2
	if d2 > 0 {
		return d2, nil
	}
	return 0, &NoValueError{"two bodies at the same position and softening 0"}
}

// Accelerations writes sum_j mu_j*(pos_j-pos_i)/(r_ij^2+softening^2)^(3/2)
// into acc, in L/t^2; mu=G*m uses L^3/t^2, positions and softening use L.
// It checks mu, pos, acc length, then softening, returning InvalidInputError.
// NoValueError denotes zero squared separation or nonfinite accelerations.
// Initial acc contents are ignored; force errors may leave partial output.
func Accelerations[T Float](mu []T, pos [][3]T, softening T, acc [][3]T) error {
	if err := checkMu(mu); err != nil {
		return err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return err
	}
	if err := checkLen("acc", len(acc), len(mu)); err != nil {
		return err
	}
	if err := checkSoftening(softening); err != nil {
		return err
	}
	clear(acc)
	e2 := softening * softening
	for i, mi := range mu {
		for j := i + 1; j < len(mu); j++ {
			d := Sub(pos[j], pos[i])
			d2, err := softenedDistance2(d, e2)
			if err != nil {
				return err
			}
			f := 1 / T(d2*sqrt(d2))
			fi, fj := mu[j]*f, mi*f
			for c, dc := range d {
				acc[i][c] = acc[i][c] + T(fi*dc)
				acc[j][c] = acc[j][c] - T(fj*dc)
			}
		}
	}
	for _, a := range acc {
		for _, x := range a {
			if !isFinite(x) {
				return &NoValueError{"an acceleration is above the largest value of the type"}
			}
		}
	}
	return nil
}

// Energy returns G times energy: sum_i mu_i*|vel_i|^2/2 minus
// sum_i<j mu_i*mu_j/sqrt(r_ij^2+softening^2), in L^5/t^4.
// mu=G*m uses L^3/t^2, pos and softening use L, and vel uses L/t.
// InvalidInputError checks mu, pos, vel, then softening in that order.
// NoValueError denotes zero squared separation or a nonfinite energy.
func Energy[T Float](mu []T, pos [][3]T, vel [][3]T, softening T) (T, error) {
	if err := checkMu(mu); err != nil {
		return 0, err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return 0, err
	}
	if err := checkVectors("vel", vel, len(mu)); err != nil {
		return 0, err
	}
	if err := checkSoftening(softening); err != nil {
		return 0, err
	}
	kin := T(0)
	for i, m := range mu {
		kin = kin + T(m*Dot(vel[i], vel[i]))
	}
	kin *= 0.5
	e2, pot := softening*softening, T(0)
	for i, mi := range mu {
		for j := i + 1; j < len(mu); j++ {
			d2, err := softenedDistance2(Sub(pos[j], pos[i]), e2)
			if err != nil {
				return 0, err
			}
			pot = pot + T(T(mi*mu[j])/sqrt(d2))
		}
	}
	e := kin - pot
	if !isFinite(e) {
		return 0, &NoValueError{"the energy is above the largest value of the type"}
	}
	return e, nil
}
