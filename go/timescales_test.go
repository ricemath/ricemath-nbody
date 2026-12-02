package nbody

import (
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
		data, err := os.ReadFile("../src/" + module + ".rs")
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
