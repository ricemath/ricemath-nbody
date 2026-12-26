package nbody

// ClosestPair returns the first pair minimizing squared separation and its distance in length units.
// InvalidInputError names pos for nonfinite parts or fewer than two bodies; NoValueError means nonfinite distance.
func ClosestPair[T Float](pos [][3]T) (first, second int, distance T, err error) {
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
	names := [...]string{"r1", "v1", "r2", "v2"}
	for i, v := range [...][3]T{r1, v1, r2, v2} {
		if err := checkVectors(names[i], [][3]T{v}, 1); err != nil {
			return err
		}
	}
	return nil
}

func checkEncounterScalar[T Float](name string, value T, positive bool) error {
	if err := checkFinite(name, value); err != nil {
		return err
	}
	return inputError(name, choose(positive, "must be above 0", "must be at least 0"),
		(positive && value <= 0) || (!positive && value < 0))
}

// LinearClosestApproach minimizes |r2-r1+(v2-v1)t| on [0,dt], returning [time,distance] in time and length units.
// InvalidInputError checks finite r1,v1,r2,v2 then finite dt>=0; NoValueError means nonfinite time or distance.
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
		t = fmin(dt, fmax(T(0), -Dot(dr, dv)/w))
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

// LinearCollisionTime solves |r2-r1+(v2-v1)t|=radiusSum on [0,dt], returning (time,hit,error), with overlap at zero.
// Positions/radii use length units, velocities length/time, dt time. InvalidInputError checks finite vectors,
// then finite radius_sum>=0 and dt>=0; NoValueError means nonfinite collision time.
func LinearCollisionTime[T Float](r1, v1, r2, v2 [3]T, radiusSum, dt T) (time T, hit bool, err error) {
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
		// Lagrange identity: b^2-a*c = a*radius_sum^2 - |dr x dv|^2. A path that only touches the
		// spheres has a double root; this form decides it without the rounding of d.
		cr := Cross(dr, dv)
		disc = T(a*radiusSum) * radiusSum
		disc -= Dot(cr, cr)
		if disc < 0 {
			return 0, false, nil
		}
		c = Dot(dr, dr) - T(radiusSum*radiusSum)
		if c <= 0 {
			return 0, true, nil
		}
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

// MergePair returns mu1+mu2, r1+(mu2/(mu1+mu2))*(r2-r1), and likewise velocity, in L^3/time^2, L, L/time.
// InvalidInputError checks mu1,r1,v1,mu2,r2,v2 for finite values and masses>=0; NoValueError means zero/nonfinite total mass.
func MergePair[T Float](mu1 T, r1, v1 [3]T, mu2 T, r2, v2 [3]T) (mass T, pos, vel [3]T, err error) {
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

// ChangeoverWeight returns dimensionless y^3*(10+y*(6*y-15)), clamped to [0,1], y=(r-rCrit/10)/(rCrit*9/10).
// Radii use length units. InvalidInputError checks finite r>=0 then finite r_crit>0; NoValueError means nonfinite result.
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

// ChangeoverWeightDerivative returns (30*y^2-60*y^3+30*y^4)/(rCrit*9/10) inside 0<y<1, else zero; y=(r-rCrit/10)/(rCrit*9/10).
// Units are inverse length. InvalidInputError checks finite r>=0 then finite r_crit>0; NoValueError means nonfinite derivative.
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

// MutualHillRadius returns cbrt((mu1+mu2)/(3*muCentral))*(a1+a2)/2 in length units; masses use L^3/time^2.
// InvalidInputError checks finite a1,a2>0, mu1,mu2>=0, mu_central>0 in order; NoValueError means nonfinite result.
func MutualHillRadius[T Float](a1, a2, mu1, mu2, muCentral T) (T, error) {
	names := [...]string{"a1", "a2", "mu1", "mu2", "mu_central"}
	for i, v := range [...]T{a1, a2, mu1, mu2, muCentral} {
		if err := checkEncounterScalar(names[i], v, i < 2 || i == 4); err != nil {
			return 0, err
		}
	}
	ratio := (mu1 + mu2) / (3 * muCentral)
	return finiteEncounterValue(cbrt(ratio) * ((a1 + a2) / 2))
}
