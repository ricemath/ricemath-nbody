package nbody

import "cmp"

// UnitSystem is the size of one length, mass and time unit, in the units the caller uses for G.
// The methods need every field finite and above 0.
type UnitSystem[T Float] struct {
	Length, Mass, Time T
}

func checkPositive[T Float](name string, v T) error {
	return inputError(name, "must be finite and above 0", !isFinite(v) || v <= 0)
}

// HenonUnitsHM86 returns the Henon unit system (G = 1, total mass 1, energy -1/4) from the total
// mass (M), the virial radius (L) and g (L^3 / (M t^2)): Time = sqrt(Length^3 / (g Mass)).
// No table of constants is used.
//
// InvalidInputError names total_mass, virial_radius or g (checked in this order) that is not
// finite and above 0. NoValueError means the time is not a finite positive value.
// Citation: Heggie and Mathieu 1986; read: none; locator missing.
func HenonUnitsHM86[T Float](totalMass, virialRadius, g T) (UnitSystem[T], error) {
	var none UnitSystem[T]
	err := cmp.Or(checkPositive("total_mass", totalMass), checkPositive("virial_radius", virialRadius), checkPositive("g", g))
	if err != nil {
		return none, err
	}
	time := sqrt(T(T(virialRadius*virialRadius)*virialRadius) / T(g*totalMass))
	if checkPositive("time", time) != nil {
		return none, &NoValueError{"the time unit is not a finite positive value"}
	}
	return UnitSystem[T]{virialRadius, totalMass, time}, nil
}

// ToHenonHM86 shifts to the center-of-mass frame and scales, in place, to total mass 1 and energy
// -1/4 (G = 1). Inputs: mu = G m in L^3/t^2, pos in L, vel in L/t. The result is the old size of
// the units: Mass is the old total mu, Length = Mass^2 / (4 |E|) with E the energy (G times)
// before scaling, and Time = sqrt(Length^3 / Mass).
//
// InvalidInputError checks mu, pos, vel, then a total of mu that is 0. NoValueError means the
// energy is not below 0 or a result is not finite. The slices are not scaled on error; they may
// be shifted to the center-of-mass frame.
// Citation: Heggie and Mathieu 1986; read: none; locator missing.
func ToHenonHM86[T Float](mu []T, pos, vel [][3]T) (UnitSystem[T], error) {
	var none UnitSystem[T]
	err := cmp.Or(checkMu(mu), checkVectors("pos", pos, len(mu)), checkVectors("vel", vel, len(mu)))
	if err != nil {
		return none, err
	}
	var mass T
	for _, m := range mu {
		mass += m
	}
	if err := cmp.Or(checkPositive("mu", mass), ToCenterOfMassFrame(mu, pos, vel)); err != nil {
		return none, err
	}
	e, err := Energy(mu, pos, vel, 0)
	if err != nil {
		return none, err
	}
	if e >= 0 {
		return none, &NoValueError{"the system is not bound (energy at least 0)"}
	}
	length := -T(mass*mass) / T(4*e)
	unit := UnitSystem[T]{length, mass, sqrt(T(T(length*length)*length) / mass)}
	// A unit size that is not finite and positive is a missing value, not an input error.
	if cmp.Or(checkPositive("length", length), checkPositive("time", unit.Time)) != nil {
		return none, &NoValueError{"a unit size is not a finite positive value"}
	}
	if err := unit.FromPhysical(pos, vel); err != nil {
		return none, err
	}
	for i := range mu {
		mu[i] /= mass
	}
	return unit, nil
}

// ToPhysical converts from system units to the caller's units: pos *= Length, vel *= Length/Time.
//
// InvalidInputError names a field of u (length, mass, time), then pos, then vel.
// NoValueError means a result is not finite; the slices are then unchanged.
func (u UnitSystem[T]) ToPhysical(pos, vel [][3]T) error {
	return u.scale(pos, vel, u.Length, u.Length/u.Time)
}

// FromPhysical is the inverse of ToPhysical: pos /= Length, vel /= Length/Time.
// It has the errors of ToPhysical.
func (u UnitSystem[T]) FromPhysical(pos, vel [][3]T) error {
	return u.scale(pos, vel, 1/u.Length, u.Time/u.Length)
}

func (u UnitSystem[T]) scale(pos, vel [][3]T, fp, fv T) error {
	err := cmp.Or(checkPositive("length", u.Length), checkPositive("mass", u.Mass), checkPositive("time", u.Time),
		checkVectors("pos", pos, len(pos)), checkVectors("vel", vel, len(pos)))
	if err != nil {
		return err
	}
	ok := isFinite(fp) && isFinite(fv)
	for i := range pos {
		ok = ok && finiteVector(Scale(fp, pos[i])) && finiteVector(Scale(fv, vel[i]))
	}
	if !ok {
		return &NoValueError{"a converted value is not finite"}
	}
	for i := range pos {
		pos[i], vel[i] = Scale(fp, pos[i]), Scale(fv, vel[i])
	}
	return nil
}
