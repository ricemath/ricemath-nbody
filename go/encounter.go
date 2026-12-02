package nbody

// ClosestPair returns the first pair i < j minimizing Dot(pos[j]-pos[i],pos[j]-pos[i]),
// and its square-root distance in length units. Ties retain pair order.
// InvalidInputError names pos for nonfinite components or fewer than two bodies;
// NoValueError reports a nonfinite minimum distance.
func ClosestPair[T Float](pos [][3]T) (int, int, T, error) {
	if err := checkVectors("pos", pos, len(pos)); err != nil {
		return 0, 0, 0, err
	}
	if len(pos) < 2 {
		return 0, 0, 0, &InvalidInputError{"pos", "must hold at least two bodies"}
	}
	bi, bj, best := 0, 1, T(0)
	for i, pi := range pos {
		for j := i + 1; j < len(pos); j++ {
			d := Sub(pos[j], pi)
			d2 := Dot(d, d)
			if (i == 0 && j == 1) || d2 < best {
				bi, bj, best = i, j, d2
			}
		}
	}
	d := sqrt(best)
	if !isFinite(d) {
		return 0, 0, 0, &NoValueError{"the minimum pair distance is not finite"}
	}
	return bi, bj, d, nil
}

func checkEncounterVectors[T Float](r1, v1, r2, v2 [3]T) error {
	for _, v := range []struct {
		name  string
		value [3]T
	}{{"r1", r1}, {"v1", v1}, {"r2", r2}, {"v2", v2}} {
		if err := checkVectors(v.name, [][3]T{v.value}, 1); err != nil {
			return err
		}
	}
	return nil
}

func checkEncounterScalar[T Float](name string, value T, positive bool) error {
	if err := checkFinite(name, value); err != nil {
		return err
	}
	if positive && value <= 0 {
		return &InvalidInputError{name, "must be above 0"}
	}
	if !positive && value < 0 {
		return &InvalidInputError{name, "must be at least 0"}
	}
	return nil
}

// LinearClosestApproach returns [time,distance] minimizing |r2-r1+(v2-v1)t|
// on [0,dt], in time and length units. Interior distances use |dr cross dv|/|dv|.
// InvalidInputError checks r1,v1,r2,v2 for finite parts, then finite nonnegative dt.
// NoValueError reports a nonfinite time or distance.
func LinearClosestApproach[T Float](r1, v1, r2, v2 [3]T, dt T) ([2]T, error) {
	if err := checkEncounterVectors(r1, v1, r2, v2); err != nil {
		return [2]T{}, err
	}
	if err := checkEncounterScalar("dt", dt, false); err != nil {
		return [2]T{}, err
	}
	dr, dv := Sub(r2, r1), Sub(v2, v1)
	w, t := Dot(dv, dv), T(0)
	if w > 0 {
		t = -Dot(dr, dv) / w
		if t < 0 {
			t = 0
		}
		if t > dt {
			t = dt
		}
	}
	var d T
	if t > 0 && t < dt {
		x := Cross(dr, dv)
		d = sqrt(Dot(x, x)) / sqrt(w)
	} else {
		p := Add(dr, Scale(t, dv))
		d = sqrt(Dot(p, p))
	}
	if !isFinite(t) || !isFinite(d) {
		return [2]T{}, &NoValueError{"the closest approach time or distance is not finite"}
	}
	return [2]T{t, d}, nil
}

// LinearCollisionTime solves |r2-r1+(v2-v1)t|=radiusSum on [0,dt]. It returns
// (time,true,nil) for contact, including initial overlap at zero; false means no contact.
// Positions and radiusSum use length units, velocities length/time, and dt time units.
// InvalidInputError checks vectors, radius_sum, then dt for finite and nonnegative scalars.
// NoValueError reports a nonfinite collision time.
func LinearCollisionTime[T Float](r1, v1, r2, v2 [3]T, radiusSum, dt T) (T, bool, error) {
	if err := checkEncounterVectors(r1, v1, r2, v2); err != nil {
		return 0, false, err
	}
	if err := checkEncounterScalar("radius_sum", radiusSum, false); err != nil {
		return 0, false, err
	}
	if err := checkEncounterScalar("dt", dt, false); err != nil {
		return 0, false, err
	}
	dr, dv := Sub(r2, r1), Sub(v2, v1)
	d := sqrt(Dot(dr, dr))
	c := (d - radiusSum) * (d + radiusSum)
	if c <= 0 {
		return 0, true, nil
	}
	a, b := Dot(dv, dv), Dot(dr, dv)
	if b >= 0 || a == 0 {
		return 0, false, nil
	}
	disc := T(b*b) - T(a*c)
	if disc < 0 {
		return 0, false, nil
	}
	t := c / (-b + sqrt(disc))
	if !isFinite(t) {
		return 0, false, &NoValueError{"the collision time is not finite"}
	}
	if t <= dt {
		return t, true, nil
	}
	return 0, false, nil
}

// MergePair returns mu1+mu2 and the weighted position and velocity using
// r1+(mu2/(mu1+mu2))*(r2-r1), likewise for velocity. Units are L^3/time^2, L, L/time.
// InvalidInputError checks mu1,r1,v1,mu2,r2,v2 in order, requiring finite vectors
// and finite nonnegative masses. NoValueError reports zero or nonfinite total mass.
func MergePair[T Float](mu1 T, r1, v1 [3]T, mu2 T, r2, v2 [3]T) (T, [3]T, [3]T, error) {
	if err := checkEncounterScalar("mu1", mu1, false); err != nil {
		return 0, [3]T{}, [3]T{}, err
	}
	if err := checkVectors("r1", [][3]T{r1}, 1); err != nil {
		return 0, [3]T{}, [3]T{}, err
	}
	if err := checkVectors("v1", [][3]T{v1}, 1); err != nil {
		return 0, [3]T{}, [3]T{}, err
	}
	if err := checkEncounterScalar("mu2", mu2, false); err != nil {
		return 0, [3]T{}, [3]T{}, err
	}
	if err := checkVectors("r2", [][3]T{r2}, 1); err != nil {
		return 0, [3]T{}, [3]T{}, err
	}
	if err := checkVectors("v2", [][3]T{v2}, 1); err != nil {
		return 0, [3]T{}, [3]T{}, err
	}
	mu := mu1 + mu2
	if mu == 0 || !isFinite(mu) {
		return 0, [3]T{}, [3]T{}, &NoValueError{"the combined mass parameter is not finite and positive"}
	}
	w := mu2 / mu
	return mu, Add(r1, Scale(w, Sub(r2, r1))), Add(v1, Scale(w, Sub(v2, v1))), nil
}

func changeoverCoordinate[T Float](r, rCrit T) (T, error) {
	if err := checkEncounterScalar("r", r, false); err != nil {
		return 0, err
	}
	if err := checkEncounterScalar("r_crit", rCrit, true); err != nil {
		return 0, err
	}
	return (r - rCrit/10) / (rCrit * 9 / 10), nil
}

func finiteEncounterValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{"the encounter quantity is not finite"}
	}
	return v, nil
}

// ChangeoverWeight returns y^3*(10+y*(6*y-15)), clamped to 0 below y=0 and
// 1 above y=1, where y=(r-rCrit/10)/(rCrit*9/10). The weight is dimensionless;
// both radii use length units. InvalidInputError checks finite r>=0, then r_crit>0.
// NoValueError reports a nonfinite result.
func ChangeoverWeight[T Float](r, rCrit T) (T, error) {
	y, err := changeoverCoordinate(r, rCrit)
	if err != nil {
		return 0, err
	}
	if y <= 0 {
		return 0, nil
	}
	if y >= 1 {
		return 1, nil
	}
	return finiteEncounterValue(T(T(y*y)*y) * T(10+T(y*T(T(6*y)-15))))
}

// ChangeoverWeightDerivative returns (30*y^2-60*y^3+30*y^4)/(rCrit*9/10)
// inside 0<y<1, otherwise zero, with y=(r-rCrit/10)/(rCrit*9/10).
// Units are inverse length. InvalidInputError checks finite r>=0, then r_crit>0;
// NoValueError reports a nonfinite derivative.
func ChangeoverWeightDerivative[T Float](r, rCrit T) (T, error) {
	y, err := changeoverCoordinate(r, rCrit)
	if err != nil {
		return 0, err
	}
	if y <= 0 || y >= 1 {
		return 0, nil
	}
	a, b, c := T(30)*y*y, T(60)*y*y*y, T(30)*y*y*y*y
	return finiteEncounterValue((T(a-b) + c) / (rCrit * 9 / 10))
}

// MutualHillRadius returns cbrt((mu1+mu2)/(3*muCentral))*(a1+a2)/2 in length units.
// Semimajor axes use length units; mass parameters use L^3/time^2.
// InvalidInputError checks finite positive a1,a2, finite nonnegative mu1,mu2,
// then finite positive mu_central, in that order. NoValueError reports a nonfinite result.
func MutualHillRadius[T Float](a1, a2, mu1, mu2, muCentral T) (T, error) {
	for _, v := range []struct {
		name     string
		value    T
		positive bool
	}{{"a1", a1, true}, {"a2", a2, true}, {"mu1", mu1, false}, {"mu2", mu2, false}, {"mu_central", muCentral, true}} {
		if err := checkEncounterScalar(v.name, v.value, v.positive); err != nil {
			return 0, err
		}
	}
	ratio := (mu1 + mu2) / (3 * muCentral)
	return finiteEncounterValue(cbrt(ratio) * ((a1 + a2) / 2))
}
