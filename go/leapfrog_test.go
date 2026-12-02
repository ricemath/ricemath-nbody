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

// Given a circular pair, when time reverses or integration is disabled, then state returns or keeps its bits.
func TestLeapfrogKdkLeapfrogDkdStateAndWorkspace(t *testing.T) {
	for _, f := range []leapIntegrator[float64]{LeapfrogKdk[float64], LeapfrogDkd[float64]} {
		p, v := [][3]float64{{}, {1, 0, 0}}, [][3]float64{{}, {0, 1, 0}}
		start := flat(p, v)
		a := make([][3]float64, 2)
		for _, mode := range []struct {
			dt    float64
			steps uint32
		}{{0.01, 0}, {0, 100}} {
			require(t, f([]float64{1, 0}, p, v, a, 0, mode.dt, mode.steps) == nil, "zero integration")
			requireBits(t, flat(p, v), start)
		}
		require(t, f([]float64{1, 0}, p, v, a, 0, 0.01, 100) == nil, "forward")
		require(t, f([]float64{1, 0}, p, v, a, 0, -0.01, 100) == nil, "backward")
		for i, x := range flat(p, v) {
			require(t, math.Abs(x-start[i]) < 1e-12, "time reversal")
		}
		require(t, errorMatches("InvalidInput:acc", f([]float64{1, 0}, p, v, a[:1], 0, 0.01, 1)), "short acc")
		p[1] = p[0]
		clear(v)
		require(t, errorMatches("NoValue", f([]float64{1, 0}, p, v, a, 0, 0.01, 1)), "collision")
	}
	p, v := [][3]float64{{}, {1, 0, 0}}, [][3]float64{{}, {0, 1, 0}}
	a, b := make([][3]float64, 2), make([][3]float64, 2)
	require(t, LeapfrogKdk([]float64{1, 0}, p, v, a, 0, 0.01, 3) == nil, "kdk")
	require(t, Accelerations([]float64{1, 0}, p, 0, b) == nil, "force")
	requireBits(t, flat(a, a), flat(b, b))
	p, v = circularState[float64]()
	a[0][0] = 42
	require(t, LeapfrogDkd([]float64{1, 0}, p, v, a, 0, 0.01, 0) == nil && a[0][0] == 42, "zero dkd scratch")
	require(t, Accelerations([]float64{1, 0}, [][3]float64{{}, {1, 0.005, 0}}, 0, b) == nil, "midpoint")
	require(t, LeapfrogDkd([]float64{1, 0}, p, v, a, 0, 0.01, 1) == nil, "dkd")
	requireBits(t, flat(a, a), flat(b, b))
}

func circularState[T Float]() ([][3]T, [][3]T) { return [][3]T{{}, {1, 0, 0}}, [][3]T{{}, {0, 1, 0}} }

func requireBits[T Float](t *testing.T, got, want []T) {
	t.Helper()
	require(t, len(got) == len(want), "length")
	for i, x := range got {
		require(t, math.Float64bits(float64(x)) == math.Float64bits(float64(want[i])), i)
	}
}

func leapEnergyError(t *testing.T, f leapIntegrator[float64], steps uint32) float64 {
	t.Helper()
	p := [][3]float64{{}, {1, 0, 0}}
	speed := math.Sqrt(0.75)
	v := [][3]float64{{0, -speed / 3, 0}, {0, 2 * speed / 3, 0}}
	mu := []float64{1, 0.5}
	a := make([][3]float64, 2)
	dt := 2 * math.Pi * math.Sqrt(((2.0/3)*(2.0/3)*(2.0/3))/1.5) / float64(steps)
	e, err := Energy(mu, p, v, 0)
	require(t, err == nil, err)
	worst := 0.0
	for range steps {
		require(t, f(mu, p, v, a, 0, dt, 1) == nil, "step")
		y, err := Energy(mu, p, v, 0)
		require(t, err == nil, err)
		worst = math.Max(worst, math.Abs((y-e)/e))
	}
	return worst
}

// Given an eccentric binary, when step size halves, then energy error decreases at second order.
func TestLeapfrogKdkLeapfrogDkdEnergyConvergence(t *testing.T) {
	for _, f := range []leapIntegrator[float64]{LeapfrogKdk[float64], LeapfrogDkd[float64]} {
		ratio := leapEnergyError(t, f, 200) / leapEnergyError(t, f, 400)
		require(t, ratio >= 3 && ratio <= 5, ratio)
	}
}

// Given conflicting invalid inputs, when called, then the first error wins before any mutation.
func TestLeapfrogKdkValidationPrecedesMutation(t *testing.T) {
	for _, f := range []leapIntegrator[float64]{LeapfrogKdk[float64], LeapfrogDkd[float64]} {
		for _, c := range []struct {
			mu, soft, dt float64
			name         string
		}{{-1, -1, math.NaN(), "mu"}, {1, -1, math.NaN(), "softening"}, {1, 0, math.NaN(), "dt"}} {
			p, v, a := [][3]float64{{}}, [][3]float64{{1, 1, 1}}, [][3]float64{{42, 42, 42}}
			require(t, errorMatches("InvalidInput:"+c.name, f([]float64{c.mu}, p, v, a, c.soft, c.dt, 0)), c.name)
			requireBits(t, flat(p, v), []float64{0, 0, 0, 1, 1, 1})
			requireBits(t, a[0][:], []float64{42, 42, 42})
		}
	}
	for _, name := range []string{"softening", "dt", "pos_c", "vel_c"} {
		p, v, a := [][3]float64{{}}, [][3]float64{{1, 1, 1}}, [][3]float64{{7, 7, 7}}
		pc, vc := [][3]float64{{math.NaN(), 0, 0}}, [][3]float64{{math.NaN(), 0, 0}}
		soft, dt := 0.0, 0.1
		switch name {
		case "softening":
			soft = -1
			dt = math.NaN()
		case "dt":
			dt = math.NaN()
		case "vel_c":
			pc[0] = [3]float64{}
		}
		require(t, errorMatches("InvalidInput:"+name, LeapfrogKdkCompensated([]float64{1}, p, v, a, pc, vc, soft, dt, 0)), name)
		requireBits(t, flat(p, v), []float64{0, 0, 0, 1, 1, 1})
		requireBits(t, a[0][:], []float64{7, 7, 7})
	}
}

func testSplitCorrections[T Float](t *testing.T) {
	t.Helper()
	c := replayCase[T]{bodies: systems(t)["chain5"]}
	p, v := c.pos(), c.vel()
	q, w := c.pos(), c.vel()
	a, b, pc, vc, qc, wc := c.work(), c.work(), c.work(), c.work(), c.work(), c.work()
	require(t, LeapfrogKdkCompensated(c.mu(), p, v, a, pc, vc, 0, T(0.0001), 123) == nil, "whole")
	for _, steps := range []uint32{7, 116} {
		require(t, LeapfrogKdkCompensated(c.mu(), q, w, b, qc, wc, 0, T(0.0001), steps) == nil, "split")
	}
	requireBits(t, flat(p, v), flat(q, w))
	requireBits(t, flat(pc, vc), flat(qc, wc))
	requireBits(t, flat(a, a), flat(b, b))
	require(t, slices.ContainsFunc(flat(pc, pc), func(x T) bool { return x != 0 }) && slices.ContainsFunc(flat(vc, vc), func(x T) bool { return x != 0 }), "nonzero corrections")
}

// Given retained corrections, when a run is split, then all outputs match a single call bit for bit.
func TestLeapfrogKdkCompensatedCorrectionsPersist(t *testing.T) {
	t.Run("float32", testSplitCorrections[float32])
	t.Run("float64", testSplitCorrections[float64])
	p, v, a := [][3]float64{{}}, [][3]float64{{1, 1, 1}}, [][3]float64{{math.NaN(), 0, 0}}
	pc, vc := [][3]float64{{0.25, 0.25, 0.25}}, [][3]float64{{-0.125, -0.125, -0.125}}
	require(t, LeapfrogKdkCompensated([]float64{1}, p, v, a, pc, vc, 0, 0.1, 0) == nil, "zero steps")
	requireBits(t, flat(p, v), []float64{0, 0, 0, 1, 1, 1})
	requireBits(t, flat(pc, vc), []float64{0.25, 0.25, 0.25, -0.125, -0.125, -0.125})
	requireBits(t, a[0][:], []float64{0, 0, 0})
}

// Given a circular float32 orbit, when Kahan updates run, then position error falls by at least fourfold.
func TestLeapfrogKdkCompensatedReducesPositionError(t *testing.T) {
	p, v := circularState[float32]()
	q, w := circularState[float32]()
	r, s := circularState[float64]()
	dt := float32(0.001)
	a := make([][3]float32, 2)
	require(t, LeapfrogKdk([]float32{1, 0}, p, v, a, 0, dt, 10000) == nil, "plain")
	require(t, LeapfrogKdkCompensated([]float32{1, 0}, q, w, a, make([][3]float32, 2), make([][3]float32, 2), 0, dt, 10000) == nil, "compensated")
	require(t, LeapfrogKdk([]float64{1, 0}, r, s, make([][3]float64, 2), 0, float64(dt), 10000) == nil, "reference")
	norm := func(p [][3]float32) float64 {
		sum := 0.0
		for i, b := range p {
			for j, x := range b {
				d := float64(x) - r[i][j]
				sum += d * d
			}
		}
		return math.Sqrt(sum)
	}
	old, newError := norm(p), norm(q)
	require(t, old > 0 && newError <= old/4, []float64{old, newError})
}
