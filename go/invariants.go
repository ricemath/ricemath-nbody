package nbody

// Momentum returns sum mu_i*vel_i in body order, G times momentum in L^4/t^3.
// InvalidInputError checks nonempty finite nonnegative mu, then vel length and finiteness.
// Inputs use mu L^3/t^2 and vel L/t. An overflow of a valid input is NoValueError.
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

// AngularMomentum returns sum mu_i*(pos_i cross vel_i), G times angular momentum in L^5/t^3.
// InvalidInputError checks nonempty finite nonnegative mu, then pos and vel lengths and finiteness.
// Inputs use mu L^3/t^2, pos L, vel L/t. An overflow of a valid input is NoValueError; the origin determines the result.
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
	if !finite3(h) {
		return [3]T{}, &NoValueError{"the angular momentum is not finite"}
	}
	return h, nil
}

// CenterOfMass returns [sum mu_i*pos_i/M, sum mu_i*vel_i/M], M=sum mu_i, in [L, L/t].
// InvalidInputError checks nonempty finite nonnegative mu, then pos and vel lengths and finiteness.
// NoValueError means zero mass. Inputs use mu L^3/t^2; sums follow body order and divide once.
// An overflow of a valid input is NoValueError.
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
	for c := range 3 {
		result[0][c] /= total
		result[1][c] /= total
	}
	if !finite3(result[0]) || !finite3(result[1]) {
		return [2][3]T{}, &NoValueError{"the center of mass is not finite"}
	}
	return result, nil
}

// ToCenterOfMassFrame subtracts CenterOfMass: pos_i-=R, vel_i-=V, including test particles.
// Units remain L and L/t; mu uses L^3/t^2. InvalidInputError checks mu, pos, vel in order.
// NoValueError means zero mass. Errors preserve both slices; an overflow of a valid input is NoValueError.
func ToCenterOfMassFrame[T Float](mu []T, pos, vel [][3]T) error {
	center, err := CenterOfMass(mu, pos, vel)
	if err != nil {
		return err
	}
	for i := range pos {
		if !finite3(Sub(pos[i], center[0])) || !finite3(Sub(vel[i], center[1])) {
			return &NoValueError{"a shifted value is not finite"}
		}
	}
	for i := range pos {
		pos[i] = Sub(pos[i], center[0])
		vel[i] = Sub(vel[i], center[1])
	}
	return nil
}

// MomentOfInertia returns sum mu_i*|pos_i-R|^2, G times centered inertia in L^5/t^2.
// Inputs use mu L^3/t^2, pos L. InvalidInputError checks mu then pos as in CenterOfMass.
// NoValueError means zero mass; an overflow of a valid input is NoValueError.
func MomentOfInertia[T Float](mu []T, pos [][3]T) (T, error) {
	return centeredProduct(mu, pos, pos)
}

// finite3 reports whether every component of v is finite.
func finite3[T Float](v [3]T) bool { return isFinite(v[0]) && isFinite(v[1]) && isFinite(v[2]) }

// MomentOfInertiaRate returns 2*sum mu_i*(pos_i-R).(vel_i-V), in L^5/t^3, including G.
// Inputs use mu L^3/t^2, pos L, vel L/t. InvalidInputError checks mu, pos, vel as in CenterOfMass.
// NoValueError means zero mass; an overflow of a valid input is NoValueError.
func MomentOfInertiaRate[T Float](mu []T, pos, vel [][3]T) (T, error) {
	result, err := centeredProduct(mu, pos, vel)
	if err != nil {
		return 0, err
	}
	if rate := 2 * result; isFinite(rate) {
		return rate, nil
	}
	return 0, &NoValueError{"the moment of inertia rate is not finite"}
}

// centeredProduct accumulates the scalar inertia or half its rate in body order.
func centeredProduct[T Float](mu []T, pos, vel [][3]T) (T, error) {
	center, err := CenterOfMass(mu, pos, vel)
	if err != nil {
		return 0, err
	}
	var result T
	for i, m := range mu {
		result += T(m * Dot(Sub(pos[i], center[0]), Sub(vel[i], center[1])))
	}
	if !isFinite(result) {
		return 0, &NoValueError{"the moment of inertia is not finite"}
	}
	return result, nil
}

// InertiaTensor returns sum mu_i*(|d_i|^2*delta_ab-d_ia*d_ib), d_i=pos_i-R, in L^5/t^2, including G.
// Inputs use mu L^3/t^2, pos L. InvalidInputError checks mu then pos as in CenterOfMass.
// NoValueError means zero mass; an overflow of a valid input is NoValueError.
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
				diagonal := choose(a == b, d2, T(0))
				tensor[a][b] += T(m * (diagonal - T(da*db)))
			}
		}
	}
	for _, row := range tensor {
		if !finite3(row) {
			return [3][3]T{}, &NoValueError{"the inertia tensor is not finite"}
		}
	}
	return tensor, nil
}
