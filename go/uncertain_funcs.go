package nbody

import "math"

var (
	changeoverNames   = []string{"r", "r_crit"}
	changeoverReasons = []string{"the slope in r is not finite", "the slope in r_crit is not finite"}
	mutualNames       = []string{"a1", "a2", "mu1", "mu2", "mu_central"}
	mutualReasons     = []string{
		"a1 has no finite slope", "a2 has no finite slope",
		"the slope in mu1 is infinite where mu1 + mu2 is 0", "the slope in mu2 is infinite where mu1 + mu2 is 0",
		"mu_central has no finite slope",
	}
	hillNames   = []string{"a", "e", "mu_body", "mu_central"}
	hillReasons = []string{
		"a has no finite slope", "e has no finite slope",
		"the slope in mu_body is infinite where mu_body is 0", "mu_central has no finite slope",
	}
	henonNames = []string{"total_mass", "virial_radius", "g"}
)

func weightPoly(y float64) float64 { return y * y * y * (10 + y*(6*y-15)) }
func slopePoly(y float64) float64  { return 30 * y * y * (1 - y) * (1 - y) }
func slope2Poly(y float64) float64 { return 60 * y * (1 - y) * (1 - 2*y) }

func changeoverInner(deriv bool, r, rc, y float64) []float64 {
	w := 0.9 * rc
	g := slopePoly(y)
	if deriv {
		g1 := slope2Poly(y)
		return []float64{g1 / (w * w), -g1*r/(0.81*rc*rc*rc) - g/(0.9*rc*rc)}
	}
	return []float64{g / w, -g * r / (0.9 * rc * rc)}
}

func changeoverSteps(deriv bool, rc float64, near0, near1 bool) float64 {
	step := 0.0
	if near0 {
		inner0 := weightPoly(0)
		if deriv {
			inner0 = slopePoly(0) / (0.9 * rc)
		}
		step = math.Max(step, math.Abs(inner0))
	}
	if near1 {
		inner1, outer := weightPoly(1), 1.0
		if deriv {
			inner1, outer = slopePoly(1)/(0.9*rc), 0
		}
		step = math.Max(step, math.Abs(inner1-outer))
	}
	return step
}

func changeoverCore[T Float](deriv bool, values [2]T, u []float64, corr [][]float64, strict bool) (Propagated[T], error) {
	var value T
	var err error
	if deriv {
		value, err = ChangeoverWeightDerivative(values[0], values[1])
	} else {
		value, err = ChangeoverWeight(values[0], values[1])
	}
	if err != nil {
		return Propagated[T]{}, err
	}
	r, rc := float64(values[0]), float64(values[1])
	y := (r - rc/10) / (rc * 0.9)
	inner := changeoverInner(deriv, r, rc, y)
	warning := ""
	if nearLow(r, u[0], 0, false) {
		warning = warnNear("r")
	} else if nearLow(rc, u[1], 0, true) {
		warning = warnNear("r_crit")
	}
	// Seams y = 0 and y = 1: the branch is decided by y; its std_dev comes from r and r_crit.
	sdY := stdDevOf([]float64{1 / (0.9 * rc), -r / (0.9 * rc * rc)}, u, corr)
	near0, near1 := math.Abs(y) <= 2*sdY, math.Abs(y-1) <= 2*sdY
	g := []float64{0, 0}
	if y > 0 && y < 1 {
		g = inner
	}
	if sdY > 0 && (near0 || near1) {
		uSide := stdDevOf(inner, u, corr)
		step := changeoverSteps(deriv, rc, near0, near1)
		if warning == "" {
			warning = warnNear("r")
		}
		if step > 0.01*uSide {
			return Propagated[T]{}, &UnavailableError{"the output jumps across a branch limit of the changeover"}
		}
		if uSide > 0 {
			k := (uSide + step) / uSide
			g = []float64{inner[0] * k, inner[1] * k}
		}
	}
	return finish(value, g, u, corr, warning, strict, changeoverReasons)
}

func changeoverU[T Float](deriv bool, r, rCrit Measured[T]) (Uncertain[T], error) {
	values, u, err := splitMeasured([]Measured[T]{r, rCrit}, changeoverNames)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := changeoverCore(deriv, [2]T(values), u, nil, false)
	return p.Output, err
}

func changeoverPropagate[T Float](deriv bool, values, stdDevs []T, corr [][]T) (Propagated[T], error) {
	if err := lenError(2, len(values), len(stdDevs)); err != nil {
		return Propagated[T]{}, err
	}
	u, err := checkSDs(stdDevs, changeoverNames)
	if err != nil {
		return Propagated[T]{}, err
	}
	c, err := checkCorr(corr, 2)
	if err != nil {
		return Propagated[T]{}, err
	}
	return changeoverCore(deriv, [2]T(values), u, c, true)
}

// ChangeoverWeightU is ChangeoverWeight with the uncertainty of r and rCrit. The value has the
// bits of the plain result. A warning names r or r_crit near its range limit, or r near a branch limit.
func ChangeoverWeightU[T Float](r, rCrit Measured[T]) (Uncertain[T], error) {
	return changeoverU(false, r, rCrit)
}

// ChangeoverWeightPropagate is ChangeoverWeightU from slices (values, std_devs, optional correlation matrix),
// with the full gradient.
func ChangeoverWeightPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return changeoverPropagate(false, values, stdDevs, correlation)
}

// ChangeoverWeightDerivativeU is ChangeoverWeightDerivative with the uncertainty of r and rCrit.
func ChangeoverWeightDerivativeU[T Float](r, rCrit Measured[T]) (Uncertain[T], error) {
	return changeoverU(true, r, rCrit)
}

// ChangeoverWeightDerivativePropagate is ChangeoverWeightDerivativeU from slices, with the full gradient.
func ChangeoverWeightDerivativePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return changeoverPropagate(true, values, stdDevs, correlation)
}

func mutualCore[T Float](values [5]T, u []float64, corr [][]float64, strict bool) (Propagated[T], error) {
	value, err := MutualHillRadius(values[0], values[1], values[2], values[3], values[4])
	if err != nil {
		return Propagated[T]{}, err
	}
	v := f64s(values[:])
	a1, a2, m1, m2, mc := v[0], v[1], v[2], v[3], v[4]
	cq := math.Cbrt((m1 + m2) / (3 * mc))
	half := (a1 + a2) / 2
	dm := half / (3 * mc * 3 * cq * cq)
	g := []float64{cq / 2, cq / 2, dm, dm, -(half * cq) / (3 * mc)}
	warning := ""
	for i, name := range mutualNames {
		if nearLow(v[i], u[i], 0, i != 2 && i != 3) {
			warning = warnNear(name)
			break
		}
	}
	return finish(value, g, u, corr, warning, strict, mutualReasons)
}

// MutualHillRadiusU is MutualHillRadius with the uncertainty of its five inputs. When mu1 + mu2 is 0
// the slope in mu1 and mu2 is infinite: with a std_dev above 0 on one of them the error is UnavailableError.
func MutualHillRadiusU[T Float](a1, a2, mu1, mu2, muCentral Measured[T]) (Uncertain[T], error) {
	values, u, err := splitMeasured([]Measured[T]{a1, a2, mu1, mu2, muCentral}, mutualNames)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := mutualCore([5]T(values), u, nil, false)
	return p.Output, err
}

// MutualHillRadiusPropagate is MutualHillRadiusU from slices, with the full gradient.
func MutualHillRadiusPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	if err := lenError(5, len(values), len(stdDevs)); err != nil {
		return Propagated[T]{}, err
	}
	u, err := checkSDs(stdDevs, mutualNames)
	if err != nil {
		return Propagated[T]{}, err
	}
	c, err := checkCorr(correlation, 5)
	if err != nil {
		return Propagated[T]{}, err
	}
	return mutualCore([5]T(values), u, c, true)
}

func hillCore[T Float](values [4]T, u []float64, corr [][]float64, strict bool) (Propagated[T], error) {
	value, err := HillRadius(values[0], values[1], values[2], values[3])
	if err != nil {
		return Propagated[T]{}, err
	}
	v := f64s(values[:])
	a, e, mb, mc := v[0], v[1], v[2], v[3]
	cq := math.Cbrt(mb / (3 * mc))
	g := []float64{(1 - e) * cq, -a * cq, a * (1 - e) / (3 * mc * 3 * cq * cq), -(a * (1 - e) * cq) / (3 * mc)}
	warning := ""
	switch {
	case nearLow(a, u[0], 0, true):
		warning = warnNear("a")
	case nearLow(e, u[1], 0, false) || nearHigh(e, u[1], 1):
		warning = warnNear("e")
	case nearLow(mb, u[2], 0, false):
		warning = warnNear("mu_body")
	case nearLow(mc, u[3], 0, true):
		warning = warnNear("mu_central")
	}
	return finish(value, g, u, corr, warning, strict, hillReasons)
}

// HillRadiusU is HillRadius with the uncertainty of a, e, muBody and muCentral.
func HillRadiusU[T Float](a, e, muBody, muCentral Measured[T]) (Uncertain[T], error) {
	values, u, err := splitMeasured([]Measured[T]{a, e, muBody, muCentral}, hillNames)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := hillCore([4]T(values), u, nil, false)
	return p.Output, err
}

// HillRadiusPropagate is HillRadiusU from slices, with the full gradient.
func HillRadiusPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	if err := lenError(4, len(values), len(stdDevs)); err != nil {
		return Propagated[T]{}, err
	}
	u, err := checkSDs(stdDevs, hillNames)
	if err != nil {
		return Propagated[T]{}, err
	}
	c, err := checkCorr(correlation, 4)
	if err != nil {
		return Propagated[T]{}, err
	}
	return hillCore([4]T(values), u, c, true)
}

// UnitSystemU is the Henon unit system with an uncertainty for each output. An unavailable
// output has NaN and the reason in its Err field.
type UnitSystemU[T Float] struct{ Length, Mass, Time Uncertain[T] }

func henonCore[T Float](values [3]T, u []float64, corr [][]float64) (UnitSystemU[T], error) {
	system, err := HenonUnitsHM86(values[0], values[1], values[2])
	if err != nil {
		return UnitSystemU[T]{}, err
	}
	v := f64s(values[:])
	m, r, g := v[0], v[1], v[2]
	t := float64(system.Time)
	warning := ""
	for i, name := range henonNames {
		if nearLow(v[i], u[i], 0, true) {
			warning = warnNear(name)
			break
		}
	}
	field := func(value T, grad []float64) Uncertain[T] {
		sd := stdDevOf(grad, u, corr)
		if math.IsInf(sd, 0) || math.IsNaN(sd) {
			nan := T(math.NaN())
			return Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{"the std_dev is not finite"}}
		}
		return Uncertain[T]{Value: value, StdDev: T(sd), Warning: warning}
	}
	return UnitSystemU[T]{
		Length: field(system.Length, []float64{0, 1, 0}),
		Mass:   field(system.Mass, []float64{1, 0, 0}),
		Time:   field(system.Time, []float64{-t / (2 * m), 3 * t / (2 * r), -t / (2 * g)}),
	}, nil
}

// HenonUnitsHM86U is HenonUnitsHM86 with the uncertainty of its three inputs.
func HenonUnitsHM86U[T Float](totalMass, virialRadius, g Measured[T]) (UnitSystemU[T], error) {
	values, u, err := splitMeasured([]Measured[T]{totalMass, virialRadius, g}, henonNames)
	if err != nil {
		return UnitSystemU[T]{}, err
	}
	return henonCore([3]T(values), u, nil)
}

// HenonUnitsHM86Propagate is HenonUnitsHM86U from slices (values, std_devs, optional correlation matrix).
func HenonUnitsHM86Propagate[T Float](values, stdDevs []T, correlation [][]T) (UnitSystemU[T], error) {
	if err := lenError(3, len(values), len(stdDevs)); err != nil {
		return UnitSystemU[T]{}, err
	}
	u, err := checkSDs(stdDevs, henonNames)
	if err != nil {
		return UnitSystemU[T]{}, err
	}
	c, err := checkCorr(correlation, 3)
	if err != nil {
		return UnitSystemU[T]{}, err
	}
	return henonCore([3]T(values), u, c)
}
