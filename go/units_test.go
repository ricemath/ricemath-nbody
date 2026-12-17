package nbody

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(math.Abs(b), 1e-3) }

// Given the mpmath reference of tests/data/units.tsv, when ToHenonHM86 scales the system, then it
// agrees to 1e-12, and ToPhysical returns the center-of-mass start values.
func TestToHenonHM86MatchesReference(t *testing.T) {
	rows := dataRows(t, "units.tsv")
	in, want := bodiesAt(rows[:len(rows)-1], 0), bodiesAt(rows[:len(rows)-1], 7)
	mu, pos, vel := in.mu(), in.pos(), in.vel()
	startPos, startVel := in.pos(), in.vel()
	require(t, ToCenterOfMassFrame(mu, startPos, startVel) == nil, "frame")
	u, err := ToHenonHM86(mu, pos, vel)
	unit := rows[len(rows)-1]
	require(t, err == nil && near(u.Mass, unit[0]) && near(u.Length, unit[1]) && near(u.Time, unit[2]), u)
	require(t, slices.EqualFunc(mu, want.mu(), near), "mu")
	require(t, slices.EqualFunc(flat(pos, vel), flat(want.pos(), want.vel()), near), "state")
	e, err := Energy(mu, pos, vel, 0)
	require(t, err == nil && math.Abs(e+0.25) < 1e-13, e)
	require(t, u.ToPhysical(pos, vel) == nil, "to physical")
	require(t, slices.EqualFunc(flat(pos, vel), flat(startPos, startVel), near), "round trip")
}

func TestHenonUnitsHM86(t *testing.T) {
	u, err := HenonUnitsHM86(2.0e30, 1.5e11, 6.6743e-11)
	want := math.Sqrt(1.5e11 * 1.5e11 * 1.5e11 / (6.6743e-11 * 2.0e30))
	require(t, err == nil && math.Abs(u.Time-want) <= 1e-14*want && u.Length == 1.5e11 && u.Mass == 2.0e30, u)
	w, err := HenonUnitsHM86[float32](1, 4, 1)
	require(t, err == nil && w.Time == 8, w)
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
		errOf(HenonUnitsHM86(0.0, 1, 1)):                     "total_mass",
		errOf(HenonUnitsHM86(1, math.NaN(), 1)):              "virial_radius",
		errOf(HenonUnitsHM86(1, 1, math.Inf(1))):             "g",
	} {
		require(t, inputName(err) == name, err)
	}
	fast := [][3]float64{{0, 9, 0}, {0, -9, 0}}
	require(t, errors.Is(errOf(ToHenonHM86(mu, pos, fast)), ErrNoValue), "unbound")
	err := UnitSystem[float64]{1e300, 1, 1e-10}.ToPhysical(pos, fast)
	require(t, errors.Is(err, ErrNoValue) && pos[1][0] == 1 && fast[0][1] == 9, err)
}
