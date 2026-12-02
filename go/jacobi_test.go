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
		v, a, jp, jv = append(v, [3]T{}), append(a, [3]T{}), append(jp, [3]T{}), append(jv, [3]T{})
	case "overflow":
		for i := range mu {
			mu[i] = T(choose(is32[T](), 3e38, 1e308))
		}
	}
	return WisdomHolman(mu, p, v, a, jp, jv, dt, 1)
}

func wisdomBounds[T Float](t *testing.T, row []string, got []T, unit float64) float64 {
	t.Helper()
	o, x := numbers(t, row[8]), numbers(t, row[11])
	scale, k := number(t, row[9]), number(t, row[10])
	require(t, len(got) == len(o) && len(x) == len(o), row[1])
	worst := 0.0
	for i, y := range got {
		require(t, math.Abs(float64(y)-o[i]) <= k*unit, []any{row[1], i, y, o[i], k * unit})
		require(t, math.Abs(float64(y)-x[i]) <= 0.05*scale+k*unit, row[1])
		worst = math.Max(worst, math.Abs(float64(y)-o[i])/unit)
	}
	return worst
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
		unit := float64(epsilon[T]()) * number(t, row[9])
		r.worst = math.Max(r.worst, wisdomBounds(t, row, flat(p, v), unit))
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

// Given hierarchical bodies, when transformed, then round trips, bulk coordinates and kinetic energy hold.
func TestToJacobiFromJacobiProperties(t *testing.T) {
	mu := []float64{1, 0.1, 0.01, 1e-4}
	pos := [][3]float64{{}, {1, 0.1, 0}, {-3, 0.5, 0.2}, {0, 7, -1}}
	vel := [][3]float64{{0.2, -0.1, 0.3}, {-1, 2, 0.1}, {0.5, -0.4, 1.2}, {-0.2, 0.7, -0.6}}
	p, v, r, w := make([][3]float64, 4), make([][3]float64, 4), make([][3]float64, 4), make([][3]float64, 4)
	require(t, ToJacobi(mu, pos, vel, p, v) == nil, "forward")
	require(t, FromJacobi(mu, p, v, r, w) == nil, "inverse")
	for j, input := range [][][3]float64{pos, vel} {
		scale := 0.0
		for _, row := range input {
			for _, y := range row {
				scale = math.Max(scale, math.Abs(y))
			}
		}
		for i, row := range [][][3]float64{r, w}[j] {
			for c, y := range row {
				require(t, math.Abs(y-input[i][c]) <= 1e-13*scale, "round_trip")
			}
		}
	}
	mass, body := 0.0, 0.0
	for i, m := range mu {
		mass += m
		body += m * Dot(vel[i], vel[i]) / 2
	}
	for j, input := range [][][3]float64{pos, vel} {
		for c := range 3 {
			center := 0.0
			for i, m := range mu {
				center += m * input[i][c]
			}
			center /= mass
			require(t, math.Abs([][3]float64{p[0], v[0]}[j][c]-center) <= 1e-13*math.Abs(center), "center_of_mass")
		}
	}
	jacobi := mass * Dot(v[0], v[0]) / 2
	mass = mu[0]
	for i, m := range mu[1:] {
		jacobi += (m * mass / (mass + m)) * Dot(v[i+1], v[i+1]) / 2
		mass += m
	}
	require(t, math.Abs(body-jacobi) <= 1e-13*math.Abs(body), "reduced_mass_kinetic_energy")
	for _, masses := range [][]float64{{2}, {2, 0}} {
		n := len(masses)
		require(t, ToJacobi(masses, pos[:n], vel[:n], p[:n], v[:n]) == nil, "single body or test particle")
		require(t, FromJacobi(masses, p[:n], v[:n], r[:n], w[:n]) == nil, "inverse")
		for i, y := range flat(r[:n], w[:n]) {
			require(t, math.Float64bits(y) == math.Float64bits(flat(pos[:n], vel[:n])[i]), "single_body_and_test_particle")
		}
	}
}

func TestToJacobiTwoBodyDifferenceBits(t *testing.T) {
	mu := []float64{2, 0.5}
	pos, vel := [][3]float64{{1, -2, 0.5}, {3, 0.25, -4}}, [][3]float64{{-1, 0.5, 2}, {0.25, -3, 4}}
	p, v := make([][3]float64, 2), make([][3]float64, 2)
	require(t, ToJacobi(mu, pos, vel, p, v) == nil, "forward")
	for j, input := range [][][3]float64{pos, vel} {
		for c, y := range [][3]float64{p[1], v[1]}[j] {
			require(t, math.Float64bits(y) == math.Float64bits(input[1][c]-input[0][c]), "relative bits")
		}
	}
}

// Given simultaneous invalid inputs, when transformed, then Rust validation order wins and outputs stay untouched.
func TestToJacobiFromJacobiValidationAndOverflow(t *testing.T) {
	for _, transform := range []func([]float64, [][3]float64, [][3]float64, [][3]float64, [][3]float64) error{ToJacobi[float64], FromJacobi[float64]} {
		valid, bad := [][3]float64{{}, {}}, [][3]float64{{math.NaN(), 0, 0}, {}}
		p, v := [][3]float64{{9, 9, 9}, {9, 9, 9}}, [][3]float64{{8, 8, 8}, {8, 8, 8}}
		before := flat(p, v)
		for _, c := range []struct {
			mu               []float64
			pos, vel, op, ov [][3]float64
			name             string
		}{
			{nil, bad, bad, p, v, "mu"},
			{[]float64{0, 1}, nil, nil, p, v, "mu"},
			{[]float64{1, 0}, bad, bad, p, v, "pos"},
			{[]float64{1, 0}, valid, bad, p, v, "vel"},
			{[]float64{1, 0}, valid, valid, nil, nil, "out_pos"},
			{[]float64{1, 0}, valid, valid, p, nil, "out_vel"},
		} {
			err := transform(c.mu, c.pos, c.vel, c.op, c.ov)
			require(t, errorMatches("InvalidInput:"+c.name, err), err)
		}
		require(t, slices.Equal(before, flat(p, v)), "validation changed outputs")
		for _, c := range []struct {
			mu  []float64
			pos [][3]float64
		}{
			{[]float64{math.MaxFloat64, math.MaxFloat64}, valid},
			{[]float64{1, 1}, [][3]float64{{math.MaxFloat64, 0, 0}, {-math.MaxFloat64, 0, 0}}},
		} {
			require(t, errorMatches("NoValue", transform(c.mu, c.pos, valid, p, v)), "arithmetic_overflow")
		}
	}
}

// Given all conics and signed times, when drift runs, then energy, angular momentum, reversal and determinant hold.
func testKeplerProperties[T Float](t *testing.T) {
	t.Helper()
	for _, e := range []float64{0, 0.5, 0.9, 0.999, 1, 1.5, 5} {
		p, v := [3]T{1, 0, 0}, [3]T{0, sqrt(T(1 + e)), 0}
		for _, dt := range []T{0.001, -0.001, 0.1, -0.1} {
			state, err := KeplerDrift(T(1), p, v, dt)
			require(t, err == nil, err)
			q, w := state[0], state[1]
			tol := 64 * float64(epsilon[T]())
			require(t, math.Abs(float64((Dot(v, v)*0.5-1/Norm(p))-(Dot(w, w)*0.5-1/Norm(q)))) <= tol, "energy")
			for c, a := range Cross(p, v) {
				require(t, math.Abs(float64(a-Cross(q, w)[c])) <= 4*tol, "angular momentum")
			}
			back, err := KeplerDrift(T(1), q, w, -dt)
			require(t, err == nil, err)
			for j, a := range [2][3]T{p, v} {
				for c, y := range a {
					require(t, math.Abs(float64(y-back[j][c])) <= 4*tol, "reversal")
				}
			}
			determinant := T(q[0]*(w[1]/v[1])) - T(w[0]*(q[1]/v[1]))
			require(t, math.Abs(float64(determinant-1)) <= tol, "determinant")
		}
	}
	p, v := [3]T{1, T(math.Copysign(0, -1)), 0}, [3]T{0, 1, T(math.Copysign(0, -1))}
	state, err := KeplerDrift(T(1), p, v, T(math.Copysign(0, -1)))
	require(t, err == nil, err)
	for j, a := range [2][3]T{p, v} {
		for c, y := range a {
			require(t, math.Float64bits(float64(y)) == math.Float64bits(float64(state[j][c])), "zero-step bits")
		}
	}
}

func TestKeplerDriftProperties(t *testing.T) {
	t.Run("float64", testKeplerProperties[float64])
	t.Run("float32", testKeplerProperties[float32])
}

func TestKeplerDriftValidationAndExtremeZeroStep(t *testing.T) {
	bad := [3]float64{math.NaN(), 0, 0}
	for _, c := range []struct {
		gm   float64
		p, v [3]float64
		dt   float64
		name string
	}{
		{0, bad, bad, math.NaN(), "gm"},
		{1, bad, bad, math.NaN(), "pos"},
		{1, [3]float64{}, bad, math.NaN(), "pos"},
		{1, [3]float64{1, 1, 1}, bad, math.NaN(), "vel"},
		{1, [3]float64{1, 1, 1}, [3]float64{}, math.NaN(), "dt"},
	} {
		_, err := KeplerDrift(c.gm, c.p, c.v, c.dt)
		require(t, errorMatches("InvalidInput:"+c.name, err), err)
	}
	for _, value := range []float64{math.MaxFloat64, 0x1p-1022, math.SmallestNonzeroFloat64} {
		p := [3]float64{value, math.Copysign(0, -1), 0}
		state, err := KeplerDrift(1, p, [3]float64{}, 0)
		require(t, err == nil, err)
		for c, y := range p {
			require(t, math.Float64bits(y) == math.Float64bits(state[0][c]), "extreme zero step")
		}
		_, err = KeplerDrift(1, p, [3]float64{}, 1)
		require(t, errorMatches("NoValue", err), err)
	}
}

// Given three bodies, when 1000 steps run, then energy error beats KDK and remains below 1e-6.
func TestWisdomHolmanEnergyErrorBelowLeapfrog(t *testing.T) {
	row := jacobiData(t, "wisdom_holman.tsv").Rows[0]
	mu, p, v := jacobiNumbers[float64](t, row[2]), jacobiVectors[float64](t, row[3]), jacobiVectors[float64](t, row[4])
	lp, lv := slices.Clone(p), slices.Clone(v)
	a, jp, jv := make([][3]float64, len(mu)), make([][3]float64, len(mu)), make([][3]float64, len(mu))
	e0, err := Energy(mu, p, v, 0)
	require(t, err == nil, err)
	dt, maxError, lfError := 2*math.Pi/100, 0.0, 0.0
	for range 1000 {
		require(t, WisdomHolman(mu, p, v, a, jp, jv, dt, 1) == nil, "WisdomHolman")
		e, err := Energy(mu, p, v, 0)
		require(t, err == nil, err)
		maxError = math.Max(maxError, math.Abs(e-e0))
		require(t, Accelerations(mu, lp, 0, a) == nil, "force")
		Kick(lv, a, dt*0.5)
		Drift(lp, lv, dt)
		require(t, Accelerations(mu, lp, 0, a) == nil, "force")
		Kick(lv, a, dt*0.5)
		e, err = Energy(mu, lp, lv, 0)
		require(t, err == nil, err)
		lfError = math.Max(lfError, math.Abs(e-e0))
	}
	require(t, maxError < 1e-6 && maxError < lfError, []float64{maxError, lfError})
}
