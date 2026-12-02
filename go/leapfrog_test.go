package nbody

import (
	"math"
	"testing"
)

// Given all generated cases and systems, when both precisions run, then every O/X
// bound and typed error name agrees, including compensation workspace errors.
func testRemainingReplay[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]func(replayCase[T]) (T, error){
		"min_free_fall_time":   func(c replayCase[T]) (T, error) { return MinFreeFallTime(c.mu(), c.pos()) },
		"min_crossing_time":    func(c replayCase[T]) (T, error) { return MinCrossingTime(c.pos(), c.vel()) },
		"hill_radius":          func(c replayCase[T]) (T, error) { return HillRadius(c.arg(0), c.arg(1), c.arg(2), c.arg(3)) },
		"virial_ratio":         func(c replayCase[T]) (T, error) { return VirialRatio(c.mu(), c.pos(), c.vel(), c.arg(0)) },
		"pair_semi_major_axis": func(c replayCase[T]) (T, error) { return PairSemiMajorAxis(c.arg(0), c.vec3(1), c.vec3(4)) },
		"pair_eccentricity":    func(c replayCase[T]) (T, error) { return PairEccentricity(c.arg(0), c.vec3(1), c.vec3(4)) },
		"min_pair_period":      func(c replayCase[T]) (T, error) { return MinPairPeriod(c.mu(), c.pos(), c.vel()) },
	}
	require(t, len(systems(t)) == 17, "system count")
	for group, rows := range [][]replayCase[T]{cases[T](t), supplementalCases[T](t, false), supplementalCases[T](t, true)} {
		total := 0
		for _, name := range [][]string{{"leapfrog_kdk", "leapfrog_dkd", "min_free_fall_time", "min_crossing_time", "hill_radius", "virial_ratio"}, {"leapfrog_kdk_compensated"}, {"pair_semi_major_axis", "pair_eccentricity", "min_pair_period"}}[group] {
			r, failures := replayRows(rows, name, func(c replayCase[T]) ([]T, error) {
				if f, ok := functions[c.function]; ok {
					y, err := f(c)
					return []T{y}, err
				}
				return replayLeapfrog(c)
			})
			require(t, failures == "", failures)
			t.Logf("%s: %+v", name, r)
			total += r.rows
		}
		require(t, total == []int{445, 282, 39}[group], total)
	}
}

func replayLeapfrog[T Float](c replayCase[T]) ([]T, error) {
	p, v, a := c.pos(), c.vel(), c.work()
	var err error
	if c.function == "leapfrog_kdk_compensated" {
		pc, vc := make([][3]T, len(c.bodies)), make([][3]T, len(c.bodies))
		for name, target := range map[string]*[][3]T{"pos": &p, "vel": &v, "acc": &a, "pos_c": &pc, "vel_c": &vc} {
			if c.label == "short_"+name && len(*target) == len(c.bodies) {
				*target = (*target)[:len(*target)-1]
			}
			if c.label == "nan_"+name {
				(*target)[0][1] = T(math.NaN())
			}
			if c.label == "inf_"+name {
				(*target)[0][2] = T(math.Inf(1))
			}
		}
		err = LeapfrogKdkCompensated(c.mu(), p, v, a, pc, vc, c.arg(0), c.arg(1), c.steps(2))
	} else {
		f := choose(c.function == "leapfrog_kdk", LeapfrogKdk[T], LeapfrogDkd[T])
		err = f(c.mu(), p, v, a, c.arg(0), c.arg(1), c.steps(2))
	}
	return flat(p, v), err
}

func TestLeapfrogKdkLeapfrogDkdLeapfrogKdkCompensatedHillRadiusMinFreeFallTimeMinCrossingTimeMinPairPeriodPairEccentricityReplay(t *testing.T) {
	t.Run("float64", testRemainingReplay[float64])
	t.Run("float32", testRemainingReplay[float32])
}
