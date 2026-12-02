package nbody

// Momentum returns G times linear momentum, sum mu_i*vel_i in body order,
// in L^4/t^3 for mu in L^3/t^2 and vel in L/t. Overflow is not reported.
// InvalidInputError checks nonempty finite nonnegative mu, then vel length and finiteness.
func Momentum[T Float](mu []T, vel [][3]T) ([3]T, error) {
	var p [3]T
	if err := checkMu(mu); err != nil {
		return p, err
	}
	if err := checkVectors("vel", vel, len(mu)); err != nil {
		return p, err
	}
	for i, m := range mu {
		p = Add(p, Scale(m, vel[i]))
	}
	return p, nil
}

// AngularMomentum returns G times angular momentum, sum mu_i*(pos_i cross vel_i),
// in L^5/t^3 for mu in L^3/t^2, pos in L and vel in L/t. Overflow is not reported.
// InvalidInputError checks nonempty finite nonnegative mu, then pos and vel lengths
// and finiteness in that order. The origin determines the angular momentum.
func AngularMomentum[T Float](mu []T, pos, vel [][3]T) ([3]T, error) {
	var h [3]T
	if err := checkMu(mu); err != nil {
		return h, err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return h, err
	}
	if err := checkVectors("vel", vel, len(mu)); err != nil {
		return h, err
	}
	for i, m := range mu {
		h = Add(h, Scale(m, Cross(pos[i], vel[i])))
	}
	return h, nil
}

// CenterOfMass returns [sum mu_i*pos_i/M, sum mu_i*vel_i/M], M=sum mu_i,
// in [L, L/t], without a factor of G. Sums follow body order and divide once.
// InvalidInputError checks nonempty finite nonnegative mu (L^3/t^2), then pos (L)
// and vel (L/t) lengths and finiteness. NoValueError means zero total mass.
// Overflow of products or sums is not reported.
func CenterOfMass[T Float](mu []T, pos, vel [][3]T) ([2][3]T, error) {
	var result [2][3]T
	if err := checkMu(mu); err != nil {
		return result, err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return result, err
	}
	if err := checkVectors("vel", vel, len(mu)); err != nil {
		return result, err
	}
	var total T
	for _, m := range mu {
		total += m
	}
	if total == 0 {
		return result, &NoValueError{"the total mass is zero"}
	}
	for i, m := range mu {
		result[0] = Add(result[0], Scale(m, pos[i]))
		result[1] = Add(result[1], Scale(m, vel[i]))
	}
	for i := range result {
		for j := range result[i] {
			result[i][j] /= total
		}
	}
	return result, nil
}

// ToCenterOfMassFrame subtracts CenterOfMass: pos_i-=R, vel_i-=V, including
// zero-mass test particles. Units remain L and L/t; mu uses L^3/t^2.
// InvalidInputError checks mu, pos, vel in order; NoValueError means zero total
// mass. On any error both slices are unchanged. Overflow is not reported.
func ToCenterOfMassFrame[T Float](mu []T, pos, vel [][3]T) error {
	center, err := CenterOfMass(mu, pos, vel)
	if err != nil {
		return err
	}
	for i := range pos {
		pos[i] = Sub(pos[i], center[0])
		vel[i] = Sub(vel[i], center[1])
	}
	return nil
}

// MomentOfInertia returns sum mu_i*|pos_i-R|^2 about the center of mass,
// G times scalar inertia in L^5/t^2 for mu in L^3/t^2 and pos in L.
// InvalidInputError checks mu, then pos as in CenterOfMass; NoValueError means
// zero total mass. Overflow is not reported.
func MomentOfInertia[T Float](mu []T, pos [][3]T) (T, error) {
	center, err := CenterOfMass(mu, pos, pos)
	if err != nil {
		return 0, err
	}
	var result T
	for i, m := range mu {
		d := Sub(pos[i], center[0])
		result = result + T(m*Dot(d, d))
	}
	return result, nil
}

// MomentOfInertiaRate returns 2*sum mu_i*(pos_i-R).(vel_i-V), G times the
// scalar inertia derivative in L^5/t^3. Inputs use mu L^3/t^2, pos L, vel L/t.
// InvalidInputError checks mu, pos, vel as in CenterOfMass; NoValueError means
// zero total mass. Overflow is not reported.
func MomentOfInertiaRate[T Float](mu []T, pos, vel [][3]T) (T, error) {
	center, err := CenterOfMass(mu, pos, vel)
	if err != nil {
		return 0, err
	}
	var result T
	for i, m := range mu {
		result = result + T(m*Dot(Sub(pos[i], center[0]), Sub(vel[i], center[1])))
	}
	return 2 * result, nil
}

// InertiaTensor returns sum mu_i*(|d_i|^2*delta_ab-d_ia*d_ib), d_i=pos_i-R,
// as three rows, G times the center-of-mass tensor in L^5/t^2.
// Inputs use mu L^3/t^2 and pos L. InvalidInputError checks mu, then pos as in
// CenterOfMass; NoValueError means zero total mass. Overflow is not reported.
func InertiaTensor[T Float](mu []T, pos [][3]T) ([3][3]T, error) {
	var tensor [3][3]T
	center, err := CenterOfMass(mu, pos, pos)
	if err != nil {
		return tensor, err
	}
	for i, m := range mu {
		d := Sub(pos[i], center[0])
		d2 := Dot(d, d)
		for a, da := range d {
			for b, db := range d {
				var diagonal T
				if a == b {
					diagonal = d2
				}
				tensor[a][b] = tensor[a][b] + T(m*(diagonal-T(da*db)))
			}
		}
	}
	return tensor, nil
}
