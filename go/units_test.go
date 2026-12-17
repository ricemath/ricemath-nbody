package nbody

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(math.Abs(b), 1e-3) }

// bodyRows joins a system into one row for each body: mu, pos, vel.
func bodyRows(mu []float64, pos, vel [][3]float64) (out []float64) {
	for i := range mu {
		out = append(append(append(out, mu[i]), pos[i][:]...), vel[i][:]...)
	}
	return out
}

// Given the mpmath reference of tests/data/units.tsv, when ToHenonHM86 scales the system, then it
// agrees to 1e-12, and ToPhysical returns the center-of-mass start values.
func TestToHenonHM86MatchesReference(t *testing.T) {
	rows := dataRows(t, "units.tsv")
	var mu, want []float64
	var pos, vel [][3]float64
	for _, v := range rows[:len(rows)-1] {
		mu, pos, vel = append(mu, v[0]), append(pos, [3]float64(v[1:4])), append(vel, [3]float64(v[4:7]))
		want = append(want, v[7:14]...)
	}
	startPos, startVel := slices.Clone(pos), slices.Clone(vel)
	require(t, ToCenterOfMassFrame(mu, startPos, startVel) == nil, "frame")
	u, err := ToHenonHM86(mu, pos, vel)
	unit := rows[len(rows)-1]
	require(t, err == nil && near(u.Mass, unit[0]) && near(u.Length, unit[1]) && near(u.Time, unit[2]), u)
	require(t, slices.EqualFunc(bodyRows(mu, pos, vel), want, near), "state")
	e, err := Energy(mu, pos, vel, 0)
	require(t, err == nil && math.Abs(e+0.25) < 1e-13, e)
	require(t, u.ToPhysical(pos, vel) == nil, "to physical")
	require(t, slices.EqualFunc(bodyRows(mu, pos, vel), bodyRows(mu, startPos, startVel), near), "round trip")
}

func TestHenonUnitsHM86(t *testing.T) {
	u, err := HenonUnitsHM86(2.0e30, 1.5e11, 6.6743e-11)
	want := math.Sqrt(1.5e11 * 1.5e11 * 1.5e11 / (6.6743e-11 * 2.0e30))
	require(t, err == nil && math.Abs(u.Time-want) <= 1e-14*want && u.Length == 1.5e11 && u.Mass == 2.0e30, u)
	w, err := HenonUnitsHM86[float32](1, 4, 1)
	require(t, err == nil && w.Time == 8, w)
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		require(t, inputName(errOf(HenonUnitsHM86(bad, 1, 1))) == "total_mass", bad)
		require(t, inputName(errOf(HenonUnitsHM86(1, bad, 1))) == "virial_radius", bad)
		require(t, inputName(errOf(HenonUnitsHM86(1, 1, bad))) == "g", bad)
	}
	require(t, errors.Is(errOf(HenonUnitsHM86(1, 1e300, 1)), ErrNoValue), "time")
}

func TestUnitsErrors(t *testing.T) {
	mu, pos, vel := []float64{1, 1}, [][3]float64{{-1, 0, 0}, {1, 0, 0}}, make([][3]float64, 2)
	for err, name := range map[error]string{
		errOf(ToHenonHM86([]float64{0, 0}, pos, vel)):        "mu",
		errOf(ToHenonHM86(nil, pos, vel)):                    "mu",
		errOf(ToHenonHM86([]float64{-1, 2}, pos, vel)):       "mu",
		errOf(ToHenonHM86(mu, pos, vel[:1])):                 "vel",
		UnitSystem[float64]{0, 1, 1}.ToPhysical(pos, vel):    "length",
		UnitSystem[float64]{1, -1, 1}.FromPhysical(pos, vel): "mass",
	} {
		require(t, inputName(err) == name, err)
	}
	fast := [][3]float64{{0, 9, 0}, {0, -9, 0}}
	require(t, errors.Is(errOf(ToHenonHM86(mu, pos, fast)), ErrNoValue), "unbound")
	err := UnitSystem[float64]{1e300, 1, 1e-10}.ToPhysical(pos, fast)
	require(t, errors.Is(err, ErrNoValue) && pos[1][0] == 1 && fast[0][1] == 9, err)
}
