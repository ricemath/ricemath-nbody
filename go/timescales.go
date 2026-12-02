package nbody

import "math"

func finiteScale[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{"the result is not finite"}
	}
	return v, nil
}

// MinFreeFallTime returns min r*sqrt(r/(mu_i+mu_j)) in t for positive-mass pairs.
// mu=G*m uses L^3/t^2 and pos L. InvalidInputError checks mu then pos.
// NoValueError denotes no positive-mass pair, a NaN pair time, or a nonfinite minimum.
func MinFreeFallTime[T Float](mu []T, pos [][3]T) (T, error) {
	if err := firstInputError(checkMu(mu), checkVectors("pos", pos, len(mu))); err != nil {
		return 0, err
	}
	return minimumPair(len(mu), func(i, j int) (T, error) {
		if m := mu[i] + mu[j]; m > 0 {
			r := Norm(Sub(pos[j], pos[i]))
			return r * sqrt(r/m), nil
		}
		return T(math.Inf(1)), nil
	})
}

// MinCrossingTime returns min sqrt(dr.dr/dv.dv) in t for moving pairs.
// pos uses L and vel L/t. InvalidInputError checks nonempty finite pos, then vel.
// NoValueError denotes no moving pair, a NaN pair time, or a nonfinite minimum.
func MinCrossingTime[T Float](pos, vel [][3]T) (T, error) {
	if len(pos) == 0 {
		return 0, &InvalidInputError{"pos", "must hold at least one body"}
	}
	if err := firstInputError(checkVectors("pos", pos, len(pos)), checkVectors("vel", vel, len(pos))); err != nil {
		return 0, err
	}
	return minimumPair(len(pos), func(i, j int) (T, error) {
		dv := Sub(vel[j], vel[i])
		if w := Dot(dv, dv); w > 0 {
			dr := Sub(pos[j], pos[i])
			return sqrt(Dot(dr, dr) / w), nil
		}
		return T(math.Inf(1)), nil
	})
}

// HillRadius returns (a*(1-e))*cbrt(muBody/(3*muCentral)) in L at periapsis.
// a uses L, e is dimensionless, and both mu values use L^3/t^2.
// InvalidInputError checks finite a>0, 0<=e<1, mu_body>=0, mu_central>0 in order.
// NoValueError denotes a nonfinite radius.
func HillRadius[T Float](a, e, muBody, muCentral T) (T, error) {
	if err := firstInputError(
		inputError("a", "must be finite and above 0", !isFinite(a) || a <= 0),
		inputError("e", "must be finite, at least 0 and below 1", !isFinite(e) || e < 0 || e >= 1),
		inputError("mu_body", "must be finite and at least 0", !isFinite(muBody) || muBody < 0),
		inputError("mu_central", "must be finite and above 0", !isFinite(muCentral) || muCentral <= 0),
	); err != nil {
		return 0, err
	}
	q := muBody / T(3*muCentral)
	return finiteScale(T(a*T(1-e)) * cbrt(q))
}

// VirialRatio returns dimensionless 2K/|W| = sum(mu*v.v)/sum(mu_i*mu_j/r_soft).
// mu uses L^3/t^2, pos and softening L, vel L/t. InvalidInputError checks
// mu, pos, vel, softening in order. NoValueError denotes zero squared distance,
// nonpositive potential sum, or a nonfinite ratio. Bulk motion contributes to K.
func VirialRatio[T Float](mu []T, pos, vel [][3]T, softening T) (T, error) {
	if err := firstInputError(checkMu(mu), checkVectors("pos", pos, len(mu)), checkVectors("vel", vel, len(mu)), checkSoftening(softening)); err != nil {
		return 0, err
	}
	k2, pot := T(0), T(0)
	for i, m := range mu {
		k2 += T(m * Dot(vel[i], vel[i]))
	}
	e2 := softening * softening
	for i, mi := range mu {
		for j := i + 1; j < len(mu); j++ {
			d2, err := softenedDistance2(Sub(pos[j], pos[i]), e2)
			if err != nil {
				return 0, err
			}
			pot += T(T(mi*mu[j]) / sqrt(d2))
		}
	}
	if pot <= 0 {
		return 0, &NoValueError{"the potential sum is not above 0"}
	}
	return finiteScale(k2 / pot)
}

func pairRadius[T Float](dr [3]T) (T, error) {
	r := Norm(dr)
	if !isFinite(r) || r <= 0 {
		return 0, &NoValueError{"the pair radius is not finite and above 0"}
	}
	return r, nil
}

func checkPair[T Float](mu T, dr, dv [3]T) (T, error) {
	if err := firstInputError(inputError("mu_pair", "must be finite and above 0", !isFinite(mu) || mu <= 0), checkVectors("dr", [][3]T{dr}, 1), inputError("dr", "must be finite and nonzero", dr == [3]T{}), checkVectors("dv", [][3]T{dv}, 1)); err != nil {
		return 0, err
	}
	return pairRadius(dr)
}

// PairSemiMajorAxis returns signed 1/(2/r-dv.dv/muPair) in L.
// muPair uses L^3/t^2, dr L, dv L/t. InvalidInputError checks positive finite
// mu_pair, finite nonzero dr, then finite dv. NoValueError denotes a zero
// reciprocal axis or nonfinite radius, intermediate, or result.
func PairSemiMajorAxis[T Float](muPair T, dr, dv [3]T) (T, error) {
	r, err := checkPair(muPair, dr, dv)
	if err != nil {
		return 0, err
	}
	w, err := finiteScale(2/r - Dot(dv, dv)/muPair)
	if err != nil {
		return 0, err
	}
	return finiteScale(1 / w)
}

// PairEccentricity returns |((dv.dv-muPair/r)*dr-(dr.dv)*dv)/muPair|, dimensionless.
// Input units and InvalidInputError checks follow PairSemiMajorAxis.
// NoValueError denotes a nonfinite radius, intermediate, or result.
func PairEccentricity[T Float](muPair T, dr, dv [3]T) (T, error) {
	r, err := checkPair(muPair, dr, dv)
	if err != nil {
		return 0, err
	}
	speed2, projection := Dot(dv, dv), Dot(dr, dv)
	if !isFinite(speed2) || !isFinite(projection) {
		return 0, &NoValueError{"the result is not finite"}
	}
	n := Sub(Scale(speed2-muPair/r, dr), Scale(projection, dv))
	return finiteScale(Norm([3]T{n[0] / muPair, n[1] / muPair, n[2] / muPair}))
}

// MinPairPeriod returns min 2*pi*a*sqrt(a/m) in t over bound positive-mass pairs.
// m=mu_i+mu_j, a=1/(2/r-dv.dv/m); mu uses L^3/t^2, pos L, vel L/t.
// InvalidInputError checks mu, pos, vel in order. NoValueError denotes no bound
// pair, zero radius, nonfinite pair mass or reciprocal axis, or nonfinite minimum.
func MinPairPeriod[T Float](mu []T, pos, vel [][3]T) (T, error) {
	if err := firstInputError(checkMu(mu), checkVectors("pos", pos, len(mu)), checkVectors("vel", vel, len(mu))); err != nil {
		return 0, err
	}
	return minimumPair(len(mu), func(i, j int) (T, error) {
		m, err := finiteScale(mu[i] + mu[j])
		if err != nil || m == 0 {
			return T(math.Inf(1)), err
		}
		dr, dv := Sub(pos[j], pos[i]), Sub(vel[j], vel[i])
		r, err := pairRadius(dr)
		if err != nil {
			return 0, err
		}
		w, err := finiteScale(2/r - Dot(dv, dv)/m)
		if err != nil || w <= 0 {
			return T(math.Inf(1)), err
		}
		a := 1 / w
		return T(T(2*math.Pi)*a) * sqrt(a/m), nil
	})
}

// Pair order and NaN rejection are shared by all minimum time scales.
func minimumPair[T Float](n int, pair func(int, int) (T, error)) (T, error) {
	best := T(math.Inf(1))
	for i := range n {
		for j := i + 1; j < n; j++ {
			v, err := pair(i, j)
			if err != nil {
				return 0, err
			}
			if isNaN(v) {
				return 0, &NoValueError{"the pair time is not finite"}
			}
			best = fmin(best, v)
		}
	}
	return finiteScale(best)
}
