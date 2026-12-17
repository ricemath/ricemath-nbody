package nbody

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(math.Abs(b), 1e-3) }

func nearVectors(a, b [][3]float64) bool {
	return slices.EqualFunc(a, b, func(x, y [3]float64) bool { return near(x[0], y[0]) && near(x[1], y[1]) && near(x[2], y[2]) })
}

// Given the mpmath reference of tests/data/units.tsv, when ToHenonHM86 scales the system, then it
// agrees to 1e-12, and ToPhysical returns the center-of-mass start values.
func TestToHenonHM86MatchesReference(t *testing.T) {
	rows := dataRows(t, "units.tsv")
	var in, want [3][][3]float64 // mu (in part 0), pos, vel
	for _, v := range rows[:len(rows)-1] {
		for k, at := range []int{0, 1, 4} {
			in[k] = append(in[k], [3]float64(v[at:at+3]))
			want[k] = append(want[k], [3]float64(v[at+7:at+10]))
		}
	}
	mu, pos, vel := make([]float64, len(in[0])), in[1], in[2]
	for i := range mu {
		mu[i] = in[0][i][0]
	}
	startPos, startVel := slices.Clone(pos), slices.Clone(vel)
	require(t, ToCenterOfMassFrame(mu, startPos, startVel) == nil, "frame")
	u, err := ToHenonHM86(mu, pos, vel)
	unit := rows[len(rows)-1]
	require(t, err == nil && near(u.Mass, unit[0]) && near(u.Length, unit[1]) && near(u.Time, unit[2]), u)
	require(t, slices.EqualFunc(mu, want[0], func(m float64, w [3]float64) bool { return near(m, w[0]) }), "mu")
	require(t, nearVectors(pos, want[1]) && nearVectors(vel, want[2]), "state")
	e, err := Energy(mu, pos, vel, 0)
	require(t, err == nil && math.Abs(e+0.25) < 1e-13, e)
	require(t, u.ToPhysical(pos, vel) == nil, "to physical")
	require(t, nearVectors(pos, startPos) && nearVectors(vel, startVel), "round trip")
}

func TestHenonUnitsHM86(t *testing.T) {
	u, err := HenonUnitsHM86(2.0e30, 1.5e11, 6.6743e-11)
	want := math.Sqrt(1.5e11 * 1.5e11 * 1.5e11 / (6.6743e-11 * 2.0e30))
	require(t, err == nil && math.Abs(u.Time-want) <= 1e-14*want && u.Length == 1.5e11 && u.Mass == 2.0e30, u)
	w, err := HenonUnitsHM86[float32](1, 4, 1)
	require(t, err == nil && w.Time == 8, w)
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		for k, name := range []string{"total_mass", "virial_radius", "g"} {
			v := [3]float64{1, 1, 1}
			v[k] = bad
			_, err = HenonUnitsHM86(v[0], v[1], v[2])
			require(t, inputName(err) == name, err)
		}
	}
	_, err = HenonUnitsHM86(1, 1e300, 1)
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestUnitsErrors(t *testing.T) {
	pos, vel := [][3]float64{{-1, 0, 0}, {1, 0, 0}}, make([][3]float64, 2)
	for _, mu := range [][]float64{{0, 0}, {}, {-1, 2}} {
		_, err := ToHenonHM86(mu, pos, vel)
		require(t, inputName(err) == "mu", err)
	}
	_, err := ToHenonHM86([]float64{1, 1}, pos, vel[:1])
	require(t, inputName(err) == "vel", err)
	fast := [][3]float64{{0, 9, 0}, {0, -9, 0}}
	_, err = ToHenonHM86([]float64{1, 1}, pos, fast)
	require(t, errors.Is(err, ErrNoValue), err)
	err = UnitSystem[float64]{0, 1, 1}.ToPhysical(pos, vel)
	require(t, inputName(err) == "length", err)
	err = UnitSystem[float64]{1, -1, 1}.FromPhysical(pos, vel)
	require(t, inputName(err) == "mass", err)
	err = UnitSystem[float64]{1e300, 1, 1e-10}.ToPhysical(pos, fast)
	require(t, errors.Is(err, ErrNoValue) && pos[1][0] == 1 && fast[0][1] == 9, err)
}
