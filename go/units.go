package nbody

import "cmp"

// UnitSystem is the size of one length, mass and time unit; every field is finite and above 0.
type UnitSystem[T Float] struct {
	Length, Mass, Time T
}

func checkPositive[T Float](name string, v T) error {
	return inputError(name, "must be finite and above 0", !isFinite(v) || v <= 0)
}

// HenonUnitsHM86 returns the Henon units (G = 1, total mass 1, energy -1/4) for the total mass,
// virial radius and g: Time = sqrt(Length^3 / (g Mass)). InvalidInputError names total_mass,
// virial_radius or g; NoValueError means no finite positive time.
// Citation: Heggie and Mathieu 1986; read: none; locator missing.
func HenonUnitsHM86[T Float](totalMass, virialRadius, g T) (u UnitSystem[T], err error) {
	err = cmp.Or(checkPositive("total_mass", totalMass), checkPositive("virial_radius", virialRadius), checkPositive("g", g))
	if err != nil {
		return u, err
	}
	time := sqrt(T(T(virialRadius*virialRadius)*virialRadius) / T(g*totalMass))
	if checkPositive("time", time) != nil {
		return u, &NoValueError{"the time unit is not a finite positive value"}
	}
	return UnitSystem[T]{virialRadius, totalMass, time}, nil
}

// ToHenonHM86 shifts to the center-of-mass frame and scales mu = G m, pos and vel in place to
// Henon units. It returns the old unit sizes: Mass = total mu, Length = Mass^2 / (4 |E|).
// InvalidInputError checks mu, pos, vel, then a total mu of 0. NoValueError means an unbound
// system or a result that is not finite; the slices are then not scaled, but may be shifted.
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

// ToPhysical converts to the caller's units: pos *= Length, vel *= Length/Time. It checks the
// fields of u, pos and vel. NoValueError means a result is not finite; the slices stay as they were.
func (u UnitSystem[T]) ToPhysical(pos, vel [][3]T) error {
	return u.scale(pos, vel, u.Length, u.Length/u.Time)
}

// FromPhysical is the inverse of ToPhysical, with the same errors.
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
