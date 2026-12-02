package nbody

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

// Given generated scalar cases, when evaluated, then O/X and input error names match Rust.
func testTimescaleReplay[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func(replayCase[T]) (T, error){
		"min_free_fall_time": func(c replayCase[T]) (T, error) { return MinFreeFallTime(c.mu(), c.pos()) },
		"min_crossing_time":  func(c replayCase[T]) (T, error) { return MinCrossingTime(c.pos(), c.vel()) },
		"hill_radius":        func(c replayCase[T]) (T, error) { return HillRadius(c.arg(0), c.arg(1), c.arg(2), c.arg(3)) },
		"virial_ratio":       func(c replayCase[T]) (T, error) { return VirialRatio(c.mu(), c.pos(), c.vel(), c.arg(0)) },
	}
	counts := map[string][2]int{"min_free_fall_time": {15, 6}, "min_crossing_time": {15, 8}, "hill_radius": {14, 7}, "virial_ratio": {29, 12}}
	for name, f := range functions {
		r := replay(t, name, func(c replayCase[T]) ([]T, error) { v, err := f(c); return []T{v}, err })
		require(t, r.rows == counts[name][0] && r.errorRows == counts[name][1] && r.xRows > 0, r)
	}
}

func TestMinFreeFallTimeMinCrossingTimeHillRadiusVirialRatioReplay(t *testing.T) {
	t.Run("float64", testTimescaleReplay[float64])
	t.Run("float32", testTimescaleReplay[float32])
}

// Given pair-element oracle rows, when evaluated, then every value and error matches its bound.
func testPairReplay[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "pair_elements_f32.tsv", "pair_elements.tsv")
	rows := table(t, "../data/"+name, "function case mu pos vel error o scale k x").Rows
	all := make([]replayCase[T], 0, len(rows))
	for _, r := range rows {
		mu, p, v := numbers(t, r[2]), numbers(t, strings.ReplaceAll(r[3], ";", ",")), numbers(t, strings.ReplaceAll(r[4], ";", ","))
		bodies := make([][7]float64, len(mu))
		for i, m := range mu {
			bodies[i] = [7]float64{m, p[3*i], p[3*i+1], p[3*i+2], v[3*i], v[3*i+1], v[3*i+2]}
		}
		args := append(append(slicesOf(mu), p...), v...)
		all = append(all, replayCase[T]{function: r[0], label: r[1], bodies: bodies, args: args, want: r[5], oracle: number(t, r[6]), scale: number(t, r[7]), k: number(t, r[8]), x: number(t, r[9]), hasX: r[9] != "-"})
	}
	total := 0
	for _, fn := range []string{"pair_semi_major_axis", "pair_eccentricity", "min_pair_period"} {
		r, failures := replayRows(all, fn, func(c replayCase[T]) ([]T, error) {
			var y T
			var err error
			switch c.function {
			case "pair_semi_major_axis":
				y, err = PairSemiMajorAxis(c.arg(0), c.vec3(1), c.vec3(4))
			case "pair_eccentricity":
				y, err = PairEccentricity(c.arg(0), c.vec3(1), c.vec3(4))
			case "min_pair_period":
				y, err = MinPairPeriod(c.mu(), c.pos(), c.vel())
			}
			return []T{y}, err
		})
		require(t, failures == "", failures)
		t.Logf("%s %s: %+v", name, fn, r)
		total += r.rows
	}
	require(t, total == 39, total)
}
func slicesOf(v []float64) []float64 { return append([]float64(nil), v...) }
func TestPairEccentricityPairSemiMajorAxisMinPairPeriodReplay(t *testing.T) {
	t.Run("float64", testPairReplay[float64])
	t.Run("float32", testPairReplay[float32])
}

// Given Rust public modules, when their names change, then the explicit Go function inventory must match.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"kick": Kick[float64], "drift": Drift[float64], "add": Add[float64], "sub": Sub[float64], "scale": Scale[float64], "dot": Dot[float64], "cross": Cross[float64], "norm": Norm[float64],
		"accelerations": Accelerations[float64], "energy": Energy[float64], "momentum": Momentum[float64], "angular_momentum": AngularMomentum[float64], "center_of_mass": CenterOfMass[float64], "to_center_of_mass_frame": ToCenterOfMassFrame[float64],
		"moment_of_inertia": MomentOfInertia[float64], "moment_of_inertia_rate": MomentOfInertiaRate[float64], "inertia_tensor": InertiaTensor[float64],
		"yoshida4": Yoshida4[float64], "triple_jump6": TripleJump6[float64], "triple_jump8": TripleJump8[float64], "suzuki4": Suzuki4[float64], "suzuki6": Suzuki6[float64],
		"closest_pair": ClosestPair[float64], "linear_closest_approach": LinearClosestApproach[float64], "linear_collision_time": LinearCollisionTime[float64], "merge_pair": MergePair[float64], "changeover_weight": ChangeoverWeight[float64], "changeover_weight_derivative": ChangeoverWeightDerivative[float64], "mutual_hill_radius": MutualHillRadius[float64],
		"to_jacobi": ToJacobi[float64], "from_jacobi": FromJacobi[float64], "kepler_drift": KeplerDrift[float64], "wisdom_holman": WisdomHolman[float64],
		"leapfrog_kdk": LeapfrogKdk[float64], "leapfrog_dkd": LeapfrogDkd[float64], "leapfrog_kdk_compensated": LeapfrogKdkCompensated[float64],
		"min_free_fall_time": MinFreeFallTime[float64], "min_crossing_time": MinCrossingTime[float64], "hill_radius": HillRadius[float64], "virial_ratio": VirialRatio[float64], "pair_semi_major_axis": PairSemiMajorAxis[float64], "pair_eccentricity": PairEccentricity[float64], "min_pair_period": MinPairPeriod[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	seen := make(map[string]bool)
	for _, module := range []string{"composition", "encounter", "gravity", "invariants", "jacobi", "leapfrog", "timescales", "vector", "stages"} {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		require(t, err == nil, err)
		source := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			require(t, ports[name] != nil, name)
			require(t, !seen[name], name)
			seen[name] = true
		}
	}
	require(t, len(seen) == 43 && len(ports) == len(seen), len(seen))
	for name := range ports {
		require(t, seen[name], name)
	}
}

func scaleClose[T Float](t *testing.T, got, want, scale T) {
	t.Helper()
	require(t, abs(got-want) <= 256*epsilon[T]()*abs(scale), []T{got, want})
}

func testTimescaleProperties[T Float](t *testing.T) {
	t.Helper()
	mu := []T{1, 1, 3}
	p := [][3]T{{-1, 0, 0}, {1, 0, 0}, {0, 3, 1}}
	q := make([][3]T, 3)
	for i, x := range p {
		q[i] = Scale(T(4), x)
	}
	a, err := MinFreeFallTime(mu, p)
	require(t, err == nil, err)
	b, err := MinFreeFallTime(mu, q)
	require(t, err == nil, err)
	scaleClose(t, b, 8*a, a)
	ratio, err := VirialRatio([]T{1, 1}, p[:2], [][3]T{{0, -0.5, 0}, {0, 0.5, 0}}, 0)
	require(t, err == nil, err)
	scaleClose(t, ratio, T(1), T(1))
	radius, err := HillRadius(T(3), T(0.5), T(2), T(7))
	require(t, err == nil, err)
	for _, c := range []struct{ a, m, factor T }{{24, 2, 8}, {3, 16, 2}} {
		r, err := HillRadius(c.a, T(0.5), c.m, T(7))
		require(t, err == nil, err)
		scaleClose(t, r, c.factor*radius, radius)
	}
	one := [][3]T{{}}
	nan := T(math.NaN())
	_, err = MinFreeFallTime([]T{1}, one)
	require(t, errorMatches("NoValue", err), err)
	_, err = MinCrossingTime(one, one)
	require(t, errorMatches("NoValue", err), err)
	_, err = HillRadius(T(1), T(1), T(1), T(1))
	require(t, errorMatches("InvalidInput:e", err), err)
	_, err = MinCrossingTime[T](nil, nil)
	require(t, errorMatches("InvalidInput:pos", err), err)
	_, err = MinCrossingTime([][3]T{{nan, 0, 0}}, nil)
	require(t, errorMatches("InvalidInput:pos", err), err)
	_, err = MinFreeFallTime[T](nil, nil)
	require(t, errorMatches("InvalidInput:mu", err), err)
	_, err = VirialRatio([]T{1}, one, nil, -1)
	require(t, errorMatches("InvalidInput:vel", err), err)
	_, err = HillRadius(nan, nan, T(-1), T(0))
	require(t, errorMatches("InvalidInput:a", err), err)
}

// Given scaled systems and invalid boundaries, when evaluated, then physical scaling and validation order hold.
func TestMinFreeFallTimeHillRadiusVirialRatioProperties(t *testing.T) {
	t.Run("float64", testTimescaleProperties[float64])
	t.Run("float32", testTimescaleProperties[float32])
}

func testPairProperties[T Float](t *testing.T) {
	t.Helper()
	r, zero := [3]T{1, 0, 0}, [3]T{}
	for _, speed := range []T{1, 1.2, 1.4, 1.7} {
		v := [3]T{0, speed, 0}
		a, err := PairSemiMajorAxis(T(1), r, v)
		require(t, err == nil, err)
		e, err := PairEccentricity(T(1), r, v)
		require(t, err == nil, err)
		if speed == 1 {
			scaleClose(t, a, T(1), T(1))
			scaleClose(t, e, T(0), T(1))
		}
		for _, dt := range []T{-0.1, 0.1, 0} {
			state, err := KeplerDrift(T(1), r, v, dt)
			require(t, err == nil, err)
			factor := T(1)
			if dt == 0 {
				state = [2][3]T{Scale(T(4), r), Scale(T(0.5), v)}
				factor = 4
			}
			axis, err := PairSemiMajorAxis(T(1), state[0], state[1])
			require(t, err == nil, err)
			scaleClose(t, axis/factor, a, abs(a)/factor)
			eccentricity, err := PairEccentricity(T(1), state[0], state[1])
			require(t, err == nil, err)
			scaleClose(t, eccentricity, e, T(1))
		}
		if a > 0 {
			period, err := MinPairPeriod([]T{1, 0}, [][3]T{zero, r}, [][3]T{zero, v})
			require(t, err == nil, err)
			big, err := MinPairPeriod([]T{1, 0}, [][3]T{zero, Scale(T(4), r)}, [][3]T{zero, Scale(T(0.5), v)})
			require(t, err == nil, err)
			scaleClose(t, big, 8*period, period)
		}
	}
}

func testPairBoundaries[T Float](t *testing.T) {
	t.Helper()
	r, zero := [3]T{1, 0, 0}, [3]T{}
	v := [3]T{0, 1, 0}
	huge := T(choose(is32[T](), math.MaxFloat32, math.MaxFloat64))
	bad := [3]T{huge, 0, 0}
	for _, mu := range [][]T{{0, 0}, {1, 0}} {
		_, err := MinPairPeriod(mu, [][3]T{zero, zero}, [][3]T{zero, zero})
		require(t, errorMatches("NoValue", err), err)
	}
	period, err := MinPairPeriod([]T{1, 0}, [][3]T{zero, r}, [][3]T{zero, zero})
	require(t, err == nil && period > 0, err)
	e, err := PairEccentricity(T(1), r, zero)
	require(t, err == nil, err)
	scaleClose(t, e, T(1), T(1))
	for _, c := range []struct {
		mu   []T
		p, v [][3]T
	}{{[]T{huge, huge}, [][3]T{zero, r}, [][3]T{zero, v}}, {[]T{1, 0}, [][3]T{zero, bad}, [][3]T{zero, v}}, {[]T{1, 0}, [][3]T{zero, r}, [][3]T{zero, bad}}} {
		_, err := MinPairPeriod(c.mu, c.p, c.v)
		require(t, errorMatches("NoValue", err), err)
	}
	for _, f := range []func(T, [3]T, [3]T) (T, error){PairSemiMajorAxis[T], PairEccentricity[T]} {
		_, err := f(T(0), zero, [3]T{T(math.NaN()), 0, 0})
		require(t, errorMatches("InvalidInput:mu_pair", err), err)
		_, err = f(T(1), zero, [3]T{T(math.NaN()), 0, 0})
		require(t, errorMatches("InvalidInput:dr", err), err)
		for _, m := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
			_, err := f(m, r, v)
			require(t, errorMatches("InvalidInput:mu_pair", err), err)
		}
	}
}

// Given bound and unbound pairs, when scaled or propagated, then orbital elements and periods obey Kepler relations.
func TestPairEccentricityMinPairPeriodProperties(t *testing.T) {
	t.Run("float64", testPairProperties[float64])
	t.Run("float32", testPairProperties[float32])
	t.Run("boundaries64", testPairBoundaries[float64])
	t.Run("boundaries32", testPairBoundaries[float32])
}

// Given multiple pairs in different orders, when searched, then the shortest bound period wins.
func TestMinPairPeriodMultiplePairsAndValidation(t *testing.T) {
	mu := []float64{1, 0, 0}
	p := [][3]float64{{}, {4, 0, 0}, {1, 0, 0}}
	v := [][3]float64{{}, {0, 0.5, 0}, {0, 1, 0}}
	period, err := MinPairPeriod(mu, p, v)
	require(t, err == nil, err)
	scaleClose(t, period, 2*math.Pi, 1.0)
	for _, order := range [][3]int{{2, 0, 1}, {1, 2, 0}} {
		masses := []float64{mu[order[0]], mu[order[1]], mu[order[2]]}
		pos := [][3]float64{p[order[0]], p[order[1]], p[order[2]]}
		vel := [][3]float64{v[order[0]], v[order[1]], v[order[2]]}
		actual, err := MinPairPeriod(masses, pos, vel)
		require(t, err == nil, err)
		requireBits(t, []float64{actual}, []float64{period})
	}
	for _, f := range []func(float64, [3]float64, [3]float64) (float64, error){PairSemiMajorAxis[float64], PairEccentricity[float64]} {
		for _, radius := range []float64{1e-200, 1e200} {
			_, err := f(1, [3]float64{radius, 0, 0}, [3]float64{})
			require(t, errorMatches("NoValue", err), err)
		}
	}
	for _, c := range []struct {
		mu   []float64
		p, v [][3]float64
		name string
	}{{nil, nil, nil, "mu"}, {mu, p[:2], v, "pos"}, {mu, p, v[:2], "vel"}} {
		_, err := MinPairPeriod(c.mu, c.p, c.v)
		require(t, errorMatches("InvalidInput:"+c.name, err), err)
	}
}
