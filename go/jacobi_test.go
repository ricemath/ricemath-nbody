package nbody

import (
	"math"
	"slices"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

// Given the shared cases, when either transform runs, then O/X and typed errors match Rust.
func testJacobiReplay[T Float](t *testing.T) {
	t.Helper()
	for name, transform := range map[string]func([]T, [][3]T, [][3]T, [][3]T, [][3]T) error{"to_jacobi": ToJacobi[T], "from_jacobi": FromJacobi[T]} {
		r := replay(t, name, func(c replayCase[T]) ([]T, error) {
			p, v := c.work(), make([][3]T, len(c.mu()))
			err := transform(c.mu(), c.pos(), c.vel(), p, v)
			return flat(p, v), err
		})
		require(t, r.rows == 122 && r.errorRows == 8 && r.xRows > 0, r)
	}
}

func TestToJacobiFromJacobiReplay(t *testing.T) {
	t.Run("float64", testJacobiReplay[float64])
	t.Run("float32", testJacobiReplay[float32])
}

func jacobiData(t *testing.T, name string) *fixture.Table {
	t.Helper()
	all, err := fixture.Read("../tests/data/" + name)
	require(t, err == nil, err)
	return all
}

// Given generated Kepler rows, when drift runs, then O/X bounds and typed errors hold.
func testKeplerReplay[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "kepler_drift_f32.tsv", "kepler_drift.tsv")
	var all []replayCase[T]
	for _, row := range jacobiData(t, name).Rows {
		index, err := strconv.Atoi(row[4])
		require(t, err == nil, err)
		all = append(all, replayCase[T]{function: row[0], label: row[1], args: numbers(t, row[2]), index: index, want: row[5], oracle: number(t, row[6]), scale: number(t, row[7]), k: number(t, row[8]), x: number(t, row[9]), hasX: row[9] != "-"})
	}
	r, failures := replayRows(all, "kepler_drift", func(c replayCase[T]) ([]T, error) {
		state, err := KeplerDrift(c.arg(0), c.vec3(1), c.vec3(4), c.arg(7))
		return append(state[0][:], state[1][:]...), err
	})
	require(t, failures == "", failures)
	t.Logf("%s: %+v", name, r)
	require(t, r.rows == choose(is32[T](), 246, 241) && r.errorRows == choose(is32[T](), 12, 13) && r.xRows == r.rows-r.errorRows, r)
}

func TestKeplerDriftReplay(t *testing.T) {
	t.Run("float64", testKeplerReplay[float64])
	t.Run("float32", testKeplerReplay[float32])
}

func wisdomError[T Float](label string) error {
	mu := []T{1, 0.001}
	p, v := [][3]T{{}, {1, 0, 0}}, [][3]T{{}, {0, 1, 0}}
	a, jp, jv := slices.Clone(p), slices.Clone(p), slices.Clone(p)
	dt := T(0.01)
	switch label {
	case "empty":
		mu = nil
	case "negative_mu":
		mu[1] = -1
	case "nan_mu":
		mu[1] = T(math.NaN())
	case "central_zero":
		mu[0] = 0
	case "short_pos":
		p = p[:1]
	case "nan_pos":
		p[0][0] = T(math.NaN())
	case "short_vel":
		v = v[:1]
	case "nan_vel":
		v[0][0] = T(math.NaN())
	case "short_acc":
		a = a[:1]
	case "nan_dt":
		dt = T(math.NaN())
	case "short_jpos":
		jp = jp[:1]
	case "short_jvel":
		jv = jv[:1]
	case "collision":
		p[1] = p[0]
	case "inner_zero":
		mu = []T{1, 1, 0}
		p = append(p, [3]T{0.5, 0, 0})
		v, a, jp, jv = append(v, [3]T{}), append(a, [3]T{}), append(jp, [3]T{}), append(jv, [3]T{})
	case "overflow":
		for i := range mu {
			mu[i] = T(choose(is32[T](), 3e38, 1e308))
		}
	}
	return WisdomHolman(mu, p, v, a, jp, jv, dt, 1)
}

// Given generated systems, when WisdomHolman runs, then O/X and typed errors match Rust.
func testWisdomReplay[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "wisdom_holman_f32.tsv", "wisdom_holman.tsv")
	table := jacobiData(t, name)
	var all []replayCase[T]
	for _, row := range table.Rows {
		mu, p, v := numbers(t, row[2]), numbers(t, row[3]), numbers(t, row[4])
		bodies := make([][7]float64, len(mu))
		for i, m := range mu {
			bodies[i] = [7]float64{m, p[3*i], p[3*i+1], p[3*i+2], v[3*i], v[3*i+1], v[3*i+2]}
		}
		o, x := numbers(t, row[8]), numbers(t, row[11])
		require(t, len(o) == len(x) && (row[7] != "-" || len(o) == 6*len(mu)), row)
		for i := range max(1, len(o)) {
			c := replayCase[T]{function: row[0], label: row[1], bodies: bodies, args: []float64{number(t, row[5]), number(t, row[6])}, want: row[7], index: i, scale: number(t, row[9]), k: number(t, row[10]), hasX: row[11] != "-"}
			if len(o) > 0 {
				c.oracle, c.x = o[i], x[i]
			}
			all = append(all, c)
		}
	}
	r, failures := replayRows(all, "wisdom_holman", func(c replayCase[T]) ([]T, error) {
		if c.want != "-" {
			return nil, wisdomError[T](c.label)
		}
		p, v := c.pos(), c.vel()
		err := WisdomHolman(c.mu(), p, v, c.work(), c.work(), c.work(), c.arg(0), c.steps(1))
		return flat(p, v), err
	})
	require(t, failures == "", failures)
	require(t, len(table.Rows) == 35 && r.errorRows == 15 && r.xRows == r.rows-15, r)
	t.Logf("%s: %d cases, %+v", name, len(table.Rows), r)
}

func TestWisdomHolmanReplay(t *testing.T) {
	t.Run("float64", testWisdomReplay[float64])
	t.Run("float32", testWisdomReplay[float32])
}
