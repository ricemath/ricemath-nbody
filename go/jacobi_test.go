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

// Given generated Kepler rows, when drift runs, then O/X bounds and error names hold.
func testKeplerReplay[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "kepler_drift_f32.tsv", "kepler_drift.tsv")
	all := jacobiData(t, name)
	require(t, slices.Equal(all.Columns, []string{"function", "case", "args", "system", "index", "error", "o", "scale", "k", "x"}), all.Columns)
	r := report{}
	for _, row := range all.Rows {
		a := numbers(t, row[2])
		require(t, len(a) == 8 && row[0] == "kepler_drift", row)
		state, err := KeplerDrift(T(a[0]), [3]T{T(a[1]), T(a[2]), T(a[3])}, [3]T{T(a[4]), T(a[5]), T(a[6])}, T(a[7]))
		r.rows++
		if row[5] != "-" {
			r.errorRows++
			require(t, errorMatches(row[5], err), []any{row[1], err})
			continue
		}
		require(t, err == nil, []any{row[1], err})
		index, err := strconv.Atoi(row[4])
		require(t, err == nil && index >= 0 && index < 6, row)
		y, o, scale, k := float64(state[index/3][index%3]), number(t, row[6]), number(t, row[7]), number(t, row[8])
		unit := float64(epsilon[T]()) * scale
		require(t, math.Abs(y-o) <= k*unit, []any{row[1], index, y, o, k * unit})
		r.worst = math.Max(r.worst, math.Abs(y-o)/unit)
		if row[9] != "-" {
			require(t, math.Abs(y-number(t, row[9])) <= 0.05*scale+k*unit, row[1])
			r.xRows++
		}
	}
	t.Logf("%s: %+v", name, r)
	require(t, r.rows == choose(is32[T](), 246, 241) && r.errorRows == choose(is32[T](), 12, 13) && r.xRows == r.rows-r.errorRows, r)
}

func TestKeplerDriftReplay(t *testing.T) {
	t.Run("float64", testKeplerReplay[float64])
	t.Run("float32", testKeplerReplay[float32])
}

func jacobiNumbers[T Float](t *testing.T, text string) []T {
	t.Helper()
	values := numbers(t, text)
	out := make([]T, len(values))
	for i, v := range values {
		out[i] = T(v)
	}
	return out
}

func jacobiVectors[T Float](t *testing.T, text string) [][3]T {
	t.Helper()
	a := jacobiNumbers[T](t, text)
	require(t, len(a)%3 == 0, text)
	out := make([][3]T, len(a)/3)
	for i := range out {
		copy(out[i][:], a[3*i:3*i+3])
	}
	return out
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
		v = append(v, [3]T{})
		a = append(a, [3]T{})
		jp = append(jp, [3]T{})
		jv = append(jv, [3]T{})
	case "overflow":
		for i := range mu {
			mu[i] = T(choose(is32[T](), 3e38, 1e308))
		}
	}
	return WisdomHolman(mu, p, v, a, jp, jv, dt, 1)
}

// Given generated systems, when WisdomHolman runs, then O/X, reversal and two-body equivalence hold.
func testWisdomReplay[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "wisdom_holman_f32.tsv", "wisdom_holman.tsv")
	all := jacobiData(t, name)
	require(t, slices.Equal(all.Columns, []string{"function", "case", "mu", "pos", "vel", "dt", "steps", "error", "o", "scale", "k", "x"}), all.Columns)
	r := report{}
	for _, row := range all.Rows {
		r.rows++
		require(t, row[0] == "wisdom_holman", row)
		if row[7] != "-" {
			r.errorRows++
			require(t, errorMatches(row[7], wisdomError[T](row[1])), row[1])
			continue
		}
		mu, p, v := jacobiNumbers[T](t, row[2]), jacobiVectors[T](t, row[3]), jacobiVectors[T](t, row[4])
		original := flat(p, v)
		a, jp, jv := slices.Clone(p), slices.Clone(p), slices.Clone(p)
		dt := T(number(t, row[5]))
		steps, err := strconv.ParseUint(row[6], 10, 32)
		require(t, err == nil, err)
		relative := func(x [][3]T) [3]T { return Sub(x[1], x[0]) }
		var expected [2][3]T
		if len(mu) == 2 && steps == 1 {
			expected, err = KeplerDrift(mu[0]+mu[1], relative(p), relative(v), dt)
			require(t, err == nil, err)
		}
		require(t, WisdomHolman(mu, p, v, a, jp, jv, dt, uint32(steps)) == nil, row[1])
		scale, k := number(t, row[9]), number(t, row[10])
		unit := float64(epsilon[T]()) * scale
		o, x := numbers(t, row[8]), numbers(t, row[11])
		got := flat(p, v)
		require(t, len(got) == len(o) && len(x) == len(o), row[1])
		for i, y := range got {
			require(t, math.Abs(float64(y)-o[i]) <= k*unit, []any{row[1], i, y, o[i], k * unit})
			require(t, math.Abs(float64(y)-x[i]) <= 0.05*scale+k*unit, row[1])
			r.worst = math.Max(r.worst, math.Abs(float64(y)-o[i])/unit)
		}
		r.xRows++
		if len(mu) == 2 && steps == 1 {
			for j, actual := range [2][3]T{relative(p), relative(v)} {
				for c, y := range actual {
					require(t, math.Abs(float64(y-expected[j][c])) <= 64*unit, row[1])
				}
			}
		}
		if steps == 1 {
			require(t, WisdomHolman(mu, p, v, a, jp, jv, -dt, 1) == nil, row[1])
			for i, y := range flat(p, v) {
				require(t, math.Abs(float64(y-original[i])) <= 1000*unit, row[1])
			}
		}
	}
	t.Logf("%s: %+v", name, r)
	require(t, r.rows == 35 && r.errorRows == 15 && r.xRows == 20, r)
}

func TestWisdomHolmanReplay(t *testing.T) {
	t.Run("float64", testWisdomReplay[float64])
	t.Run("float32", testWisdomReplay[float32])
}
