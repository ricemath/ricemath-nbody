package nbody

import (
	"io/fs"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func supplementalCases[T Float](t *testing.T, pair bool) []replayCase[T] {
	t.Helper()
	name, columns := "leapfrog_compensated", "function case args system index error o scale k x"
	if pair {
		name, columns = "pair_elements", "function case mu pos vel error o scale k x"
	}
	name += choose(is32[T](), "_f32.tsv", ".tsv")
	sys := systems(t)
	circular := slices.Clone(sys["kepler"])
	circular[1][0], circular[1][4], circular[1][5], circular[1][6] = 0, 0, 1, 0
	sys["circular"] = circular
	rows := repoTable(t, "tests/data/"+name, columns).Rows
	all := make([]replayCase[T], 0, len(rows))
	for _, r := range rows {
		c := replayCase[T]{function: r[0], label: r[1], args: numbers(t, r[2]), want: r[5], oracle: number(t, r[6]), scale: number(t, r[7]), k: number(t, r[8]), x: number(t, r[9]), hasX: r[9] != "-"}
		if pair {
			p, v := numbers(t, strings.ReplaceAll(r[3], ";", ",")), numbers(t, strings.ReplaceAll(r[4], ";", ","))
			c.bodies = make([][7]float64, len(c.args))
			for i, m := range c.args {
				c.bodies[i] = [7]float64{m, p[3*i], p[3*i+1], p[3*i+2], v[3*i], v[3*i+1], v[3*i+2]}
			}
			c.args = append(append(c.args, p...), v...)
		} else {
			c.bodies, c.index = sys[r[3]], int(number(t, r[4]))
		}
		all = append(all, c)
	}
	return all
}

// Given Rust public modules, when their names change, then the explicit Go function inventory must match.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"kick": Kick[float64], "drift": Drift[float64], "add": Add[float64], "sub": Sub[float64], "scale": Scale[float64], "dot": Dot[float64], "cross": Cross[float64], "norm": Norm[float64],
		"accelerations": Accelerations[float64], "energy": Energy[float64], "momentum": Momentum[float64], "angular_momentum": AngularMomentum[float64], "center_of_mass": CenterOfMass[float64], "to_center_of_mass_frame": ToCenterOfMassFrame[float64],
		"moment_of_inertia": MomentOfInertia[float64], "moment_of_inertia_rate": MomentOfInertiaRate[float64], "inertia_tensor": InertiaTensor[float64],
		"yoshida4": Yoshida4[float64], "triple_jump6": TripleJump6[float64], "triple_jump8": TripleJump8[float64], "suzuki4": Suzuki4[float64], "suzuki6": Suzuki6[float64], "yoshida6": Yoshida6[float64],
		"closest_pair": ClosestPair[float64], "linear_closest_approach": LinearClosestApproach[float64], "linear_collision_time": LinearCollisionTime[float64], "merge_pair": MergePair[float64], "changeover_weight": ChangeoverWeight[float64], "changeover_weight_derivative": ChangeoverWeightDerivative[float64], "mutual_hill_radius": MutualHillRadius[float64],
		"to_jacobi": ToJacobi[float64], "from_jacobi": FromJacobi[float64], "kepler_drift": KeplerDrift[float64], "wisdom_holman": WisdomHolman[float64],
		"leapfrog_kdk": LeapfrogKdk[float64], "leapfrog_dkd": LeapfrogDkd[float64], "leapfrog_kdk_compensated": LeapfrogKdkCompensated[float64],
		"min_free_fall_time": MinFreeFallTime[float64], "min_crossing_time": MinCrossingTime[float64], "hill_radius": HillRadius[float64], "virial_ratio": VirialRatio[float64], "pair_semi_major_axis": PairSemiMajorAxis[float64], "pair_eccentricity": PairEccentricity[float64], "min_pair_period": MinPairPeriod[float64],
		"accelerations_tree_bh86": AccelerationsTreeBH86[float64], "accelerations_tiled_nhp07": AccelerationsTiledNHP07[float64], "henon_units_hm86": HenonUnitsHM86[float64], "to_henon_hm86": ToHenonHM86[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	seen := make(map[string]bool)
	for _, module := range []string{"composition", "encounter", "gravity", "invariants", "jacobi", "leapfrog", "timescales", "vector", "stages", "tree", "gravity_tiled", "units"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		require(t, err == nil, err)
		source := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			require(t, ports[name] != nil && !seen[name], name)
			seen[name] = true
		}
	}
	require(t, len(seen) == 48 && len(ports) == len(seen), len(seen))
}
