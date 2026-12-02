package nbody

import (
	"math"
	"slices"
	"strconv"
	"testing"
)

type leapIntegrator[T Float] func([]T, [][3]T, [][3]T, [][3]T, T, T, uint32) error

// Given generated cases, when both splittings run, then O/X values and typed errors match.
func testLeapfrogReplay[T Float](t *testing.T) {
	t.Helper()
	for name, f := range map[string]leapIntegrator[T]{"leapfrog_kdk": LeapfrogKdk[T], "leapfrog_dkd": LeapfrogDkd[T]} {
		r := replay(t, name, func(c replayCase[T]) ([]T, error) {
			p, v := c.pos(), c.vel()
			err := f(c.mu(), p, v, c.work(), c.arg(0), c.arg(1), c.steps(2))
			return flat(p, v), err
		})
		require(t, r.rows == 186 && r.errorRows == 12, r)
	}
	require(t, len(systems(t)) == 17, "system count")
}
func TestLeapfrogKdkLeapfrogDkdReplay(t *testing.T) {
	t.Run("float64", testLeapfrogReplay[float64])
	t.Run("float32", testLeapfrogReplay[float32])
}

// Given additional generated tables, when parsed, then each component retains its own bound.
func extraCases[T Float](t *testing.T, name string) []replayCase[T] {
	t.Helper()
	rows := table(t, "../data/"+name, "function case args system index error o scale k x").Rows
	sys := systems(t)
	circular := slices.Clone(sys["kepler"])
	circular[1][0] = 0
	circular[1][4] = 0
	circular[1][5] = 1
	circular[1][6] = 0
	sys["circular"] = circular
	all := make([]replayCase[T], 0, len(rows))
	for _, r := range rows {
		i, err := strconv.Atoi(r[4])
		require(t, err == nil, err)
		b, ok := sys[r[3]]
		require(t, ok, r[3])
		all = append(all, replayCase[T]{function: r[0], label: r[1], args: numbers(t, r[2]), bodies: b, index: i, want: r[5], oracle: number(t, r[6]), scale: number(t, r[7]), k: number(t, r[8]), x: number(t, r[9]), hasX: r[9] != "-"})
	}
	return all
}
func testCompensatedReplay[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "leapfrog_compensated_f32.tsv", "leapfrog_compensated.tsv")
	r, failures := replayRows(extraCases[T](t, name), "leapfrog_kdk_compensated", func(c replayCase[T]) ([]T, error) {
		p, v, a := c.pos(), c.vel(), c.work()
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
		err := LeapfrogKdkCompensated(c.mu(), p, v, a, pc, vc, c.arg(0), c.arg(1), c.steps(2))
		return flat(p, v), err
	})
	require(t, failures == "", failures)
	require(t, r.rows == 282 && r.errorRows == 18 && r.xRows > 200, r)
	t.Logf("%s: %+v", name, r)
}
func TestLeapfrogKdkCompensatedReplay(t *testing.T) {
	t.Run("float64", testCompensatedReplay[float64])
	t.Run("float32", testCompensatedReplay[float32])
}
