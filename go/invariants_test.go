package nbody

import (
	"errors"
	"math"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

func invariantValues[T Float](name string, mu []T, pos, vel [][3]T) ([]T, error) {
	switch name {
	case "momentum":
		v, err := Momentum(mu, vel)
		return v[:], err
	case "angular_momentum":
		v, err := AngularMomentum(mu, pos, vel)
		return v[:], err
	case "center_of_mass":
		v, err := CenterOfMass(mu, pos, vel)
		return append(v[0][:], v[1][:]...), err
	case "to_center_of_mass_frame":
		err := ToCenterOfMassFrame(mu, pos, vel)
		return flat(pos, vel), err
	case "moment_of_inertia":
		v, err := MomentOfInertia(mu, pos)
		return []T{v}, err
	case "moment_of_inertia_rate":
		v, err := MomentOfInertiaRate(mu, pos, vel)
		return []T{v}, err
	default:
		v, err := InertiaTensor(mu, pos)
		return append(append(v[0][:], v[1][:]...), v[2][:]...), err
	}
}

// Given generated fixtures, when replayed, then all 222 rows meet O/X bounds and typed errors.
func testInvariantsReplay[T Float](t *testing.T) {
	t.Helper()
	for name, counts := range map[string][2]int{
		"momentum": {28, 4}, "angular_momentum": {30, 6},
		"center_of_mass": {49, 7}, "to_center_of_mass_frame": {115, 7},
	} {
		r := replay(t, name, func(c replayCase[T]) ([]T, error) {
			return invariantValues(c.function, c.mu(), c.pos(), c.vel())
		})
		require(t, r.rows == counts[0] && r.errorRows == counts[1] && r.xRows > 0, r)
	}
}

func TestMomentumAngularMomentumCenterOfMassToCenterOfMassFrameReplay(t *testing.T) {
	t.Run("float64", testInvariantsReplay[float64])
	t.Run("float32", testInvariantsReplay[float32])
}

func inertiaVectors[T Float](t *testing.T, text string) [][3]T {
	t.Helper()
	v := numbers(t, text)
	require(t, len(v)%3 == 0, "incomplete vector")
	out := make([][3]T, len(v)/3)
	for i := range out {
		out[i] = [3]T{T(v[3*i]), T(v[3*i+1]), T(v[3*i+2])}
	}
	return out
}

func checkTensor[T Float](t *testing.T, mu []T, pos [][3]T, values []T, factor float64) {
	t.Helper()
	i, err := MomentOfInertia(mu, pos)
	require(t, err == nil, err)
	bound := 16 * factor * math.Abs(float64(i))
	trace := float64(T(values[0]+values[4]) + values[8])
	require(t, math.Abs(trace-2*float64(i)) <= bound, "tensor trace")
	for _, pair := range [][2]int{{1, 3}, {2, 6}, {5, 7}} {
		require(t, math.Abs(float64(values[pair[0]])-float64(values[pair[1]])) <= bound, "tensor symmetry")
	}
}

// Given inertia oracle tables, when evaluated, then all 63 rows satisfy O/X and tensor properties.
func testInertiaOracle[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "inertia_f32.tsv", "inertia.tsv")
	all, err := fixture.Read("../tests/data/" + name)
	require(t, err == nil, err)
	require(t, slices.Equal(all.Columns, []string{"function", "case", "mu", "pos", "vel", "error", "o", "scale", "k", "x"}), all.Columns)
	r := report{}
	for _, row := range all.Rows {
		t.Run(row[0]+"/"+row[1], func(t *testing.T) {
			masses := numbers(t, row[2])
			mu := make([]T, len(masses))
			for i, m := range masses {
				mu[i] = T(m)
			}
			pos, vel := inertiaVectors[T](t, row[3]), inertiaVectors[T](t, row[4])
			if row[1] == "short_pos" {
				pos = pos[:len(pos)-1]
			}
			if row[1] == "short_vel" {
				vel = vel[:len(vel)-1]
			}
			got, err := invariantValues(row[0], mu, pos, vel)
			r.rows++
			if row[5] != "-" {
				r.errorRows++
				require(t, errorMatches(row[5], err), err)
				return
			}
			require(t, err == nil, err)
			factor := number(t, row[8]) * float64(epsilon[T]())
			oracle, scales, xs := numbers(t, row[6]), numbers(t, row[7]), numbers(t, row[9])
			require(t, len(got) == len(oracle) && len(got) == len(scales) && len(got) == len(xs), row)
			for j, v := range got {
				y, scale := float64(v), scales[j]
				delta := math.Abs(y - oracle[j])
				require(t, delta <= factor*scale, []any{"O", j, y, oracle[j], factor * scale})
				require(t, math.Abs(y-xs[j]) <= math.Max(factor, 1e-12)*scale, []any{"X", j, y, xs[j]})
				if scale > 0 {
					r.worst = math.Max(r.worst, delta/(float64(epsilon[T]())*scale))
				}
			}
			r.xRows++
			if row[0] == "inertia_tensor" {
				checkTensor(t, mu, pos, got, factor)
			}
		})
	}
	t.Logf("%s: %+v", name, r)
	require(t, r.rows == 63 && r.errorRows > 0 && r.xRows > 0, r)
}

func TestMomentOfInertiaMomentOfInertiaRateInertiaTensorOracleBothTypes(t *testing.T) {
	t.Run("float64", testInertiaOracle[float64])
	t.Run("float32", testInertiaOracle[float32])
}

func testInertiaProperties[T Float](t *testing.T) {
	t.Helper()
	mu := []T{1, 2, 1, 0}
	pos := [][3]T{{-2, 1, 0.5}, {1, -1, 2}, {0, 3, -1}, {8, 8, 8}}
	vel := [][3]T{{0.5, -1, 0}, {1, 0.5, -0.5}, {-1, 0, 1}, {4, 4, 4}}
	i, err := MomentOfInertia(mu, pos)
	require(t, err == nil, err)
	rate, err := MomentOfInertiaRate(mu, pos, vel)
	require(t, err == nil, err)
	for _, tau := range []T{0.25, 1, 2} {
		advanced := func(sign T) [][3]T {
			out := slices.Clone(pos)
			for j := range out {
				out[j] = Add(out[j], Scale(T(sign*tau), vel[j]))
			}
			return out
		}
		plus, err := MomentOfInertia(mu, advanced(1))
		require(t, err == nil, err)
		minus, err := MomentOfInertia(mu, advanced(-1))
		require(t, err == nil, err)
		bound := 64 * float64(epsilon[T]()) * (math.Abs(float64(plus)) + math.Abs(float64(minus)) + math.Abs(float64(rate)))
		require(t, math.Abs((float64(plus)-float64(minus))/(2*float64(tau))-float64(rate)) <= bound, "inertia derivative")
	}
	shifted := slices.Clone(pos)
	for j := range shifted {
		shifted[j] = Add(shifted[j], [3]T{16, 16, 16})
	}
	translated, err := MomentOfInertia(mu, shifted)
	require(t, err == nil && math.Abs(float64(translated)-float64(i)) <= 16*float64(epsilon[T]())*float64(i), "translation")
	for _, name := range []string{"moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor"} {
		values, err := invariantValues(name, []T{2}, [][3]T{{3, -4, 5}}, [][3]T{{1, 2, 3}})
		require(t, err == nil, err)
		for _, value := range values {
			require(t, math.Float64bits(float64(value)) == math.Float64bits(0), "single body inertia")
		}
	}
	testInvariantValidation[T](t)
}

func TestMomentOfInertiaInertiaTensorPropertiesAndValidationBothTypes(t *testing.T) {
	t.Run("float64", testInertiaProperties[float64])
	t.Run("float32", testInertiaProperties[float32])
}

// Given invalid inputs, when evaluated, then argument order matches Rust and frame errors preserve state.
func testInvariantValidation[T Float](t *testing.T) {
	t.Helper()
	valid := [][3]T{{}}
	invalid := [][3]T{{T(math.NaN()), 0, 0}}
	for _, name := range []string{"momentum", "angular_momentum", "center_of_mass", "to_center_of_mass_frame", "moment_of_inertia", "moment_of_inertia_rate", "inertia_tensor"} {
		for _, mu := range [][]T{nil, {-1}, {T(math.Inf(1))}, {T(math.NaN())}} {
			_, err := invariantValues(name, mu, invalid, invalid)
			require(t, errorMatches("InvalidInput:mu", err), err)
		}
		_, err := invariantValues(name, []T{0}, invalid, invalid)
		field := choose(name == "momentum", "vel", "pos")
		require(t, errorMatches("InvalidInput:"+field, err), err)
		if name != "momentum" && name != "angular_momentum" {
			_, err = invariantValues(name, []T{0}, valid, valid)
			var noValue *NoValueError
			require(t, errors.As(err, &noValue) && errors.Is(err, ErrNoValue), err)
		}
		if name == "momentum" || name == "angular_momentum" || name == "center_of_mass" || name == "to_center_of_mass_frame" || name == "moment_of_inertia_rate" {
			_, err = invariantValues(name, []T{0}, valid, invalid)
			var input *InvalidInputError
			require(t, errors.As(err, &input) && input.Name == "vel", err)
		}
	}
}

func invariantSystem[T Float]() ([]T, [][3]T, [][3]T) {
	return []T{3, 4, 5}, [][3]T{{1, 3, 0.5}, {-2, -1, 0}, {1, -1, -0.25}}, [][3]T{{0.1, 0, 0}, {0, -0.2, 0.05}, {0.3, 0.1, 0}}
}

func TestToCenterOfMassFrameHasZeroMomentumAndCenter(t *testing.T) {
	mu, pos, vel := invariantSystem[float64]()
	require(t, ToCenterOfMassFrame(mu, pos, vel) == nil, "frame")
	for _, name := range []string{"momentum", "center_of_mass"} {
		values, err := invariantValues(name, mu, pos, vel)
		require(t, err == nil, err)
		for _, v := range values {
			require(t, math.Abs(v) <= 1e-14, v)
		}
	}
}

func TestMomentumCenterOfMassTranslationPreservesVelocityBits(t *testing.T) {
	mu, pos, vel := invariantSystem[float64]()
	p, err := Momentum(mu, vel)
	require(t, err == nil, err)
	c, err := CenterOfMass(mu, pos, vel)
	require(t, err == nil, err)
	for i := range pos {
		pos[i] = Add(pos[i], [3]float64{64, -32, 8})
	}
	moved, err := CenterOfMass(mu, pos, vel)
	require(t, err == nil, err)
	translated, err := Momentum(mu, vel)
	require(t, err == nil, err)
	for j := range 3 {
		require(t, math.Float64bits(p[j]) == math.Float64bits(translated[j]), "momentum bits")
		require(t, math.Float64bits(c[1][j]) == math.Float64bits(moved[1][j]), "bulk velocity bits")
	}
}

func TestMomentumAngularMomentumLeapfrogConservation(t *testing.T) {
	mu, pos, vel := invariantSystem[float64]()
	p, err := Momentum(mu, vel)
	require(t, err == nil, err)
	l, err := AngularMomentum(mu, pos, vel)
	require(t, err == nil, err)
	var ps, ls [3]float64
	for i, m := range mu {
		for j := range 3 {
			ps[j] += math.Abs(m * vel[i][j])
			a, b := (j+1)%3, (j+2)%3
			ls[j] += m * (math.Abs(pos[i][a]*vel[i][b]) + math.Abs(pos[i][b]*vel[i][a]))
		}
	}
	acc := make([][3]float64, len(mu))
	require(t, Accelerations(mu, pos, 0, acc) == nil, "force")
	Kick(vel, acc, 0.005)
	Drift(pos, vel, 0.01)
	require(t, Accelerations(mu, pos, 0, acc) == nil, "force")
	Kick(vel, acc, 0.005)
	afterP, err := Momentum(mu, vel)
	require(t, err == nil, err)
	afterL, err := AngularMomentum(mu, pos, vel)
	require(t, err == nil, err)
	for j := range 3 {
		require(t, math.Abs(afterP[j]-p[j]) <= 1e-13*ps[j], "momentum conservation")
		require(t, math.Abs(afterL[j]-l[j]) <= 1e-13*ls[j], "angular momentum conservation")
	}
}

func TestToCenterOfMassFrameZeroMassAndErrorsLeaveStateUnchanged(t *testing.T) {
	mu, pos, vel := invariantSystem[float64]()
	for _, name := range []string{"zero_mass", "mu", "pos", "vel"} {
		t.Run(name, func(t *testing.T) {
			m, p, v := slices.Clone(mu), slices.Clone(pos), slices.Clone(vel)
			want := "InvalidInput:" + name
			switch name {
			case "zero_mass":
				clear(m)
				want = "NoValue"
				_, err := CenterOfMass(m, p, v)
				require(t, errorMatches(want, err), err)
			case "mu":
				m[0] = -1
			case "pos":
				p = p[:len(p)-1]
			case "vel":
				v[0][0] = math.NaN()
			}
			before := flat(p, v)
			err := ToCenterOfMassFrame(m, p, v)
			require(t, errorMatches(want, err), err)
			for j, value := range flat(p, v) {
				require(t, math.Float64bits(value) == math.Float64bits(before[j]), "state changed")
			}
		})
	}
}
