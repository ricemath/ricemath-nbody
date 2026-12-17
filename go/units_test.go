package nbody

import (
	"errors"
	"math"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(math.Abs(b), 1e-3) }

func nearVectors(a, b [][3]float64) bool {
	for i := range a {
		for c := range 3 {
			if !near(a[i][c], b[i][c]) {
				return false
			}
		}
	}
	return len(a) == len(b)
}

type unitsSystem struct {
	mu       []float64
	pos, vel [][3]float64
}

// unitsData reads tests/data/units.tsv: the input system, the scaled system and M, L, T.
func unitsData(t *testing.T) (in, out unitsSystem, unit []float64) {
	t.Helper()
	rows := dataRows(t, "units.tsv")
	unit = rows[len(rows)-1]
	for _, v := range rows[:len(rows)-1] {
		require(t, len(v) == 14, v)
		for k, s := range []*unitsSystem{&in, &out} {
			b := v[7*k:]
			s.mu = append(s.mu, b[0])
			s.pos = append(s.pos, [3]float64{b[1], b[2], b[3]})
			s.vel = append(s.vel, [3]float64{b[4], b[5], b[6]})
		}
	}
	return in, out, unit
}

// Given the mpmath reference, when ToHenonHM86 scales the system, then it agrees to 1e-12.
func TestToHenonHM86MatchesReference(t *testing.T) {
	s, want, unit := unitsData(t)
	u, err := ToHenonHM86(s.mu, s.pos, s.vel)
	require(t, err == nil && near(u.Mass, unit[0]) && near(u.Length, unit[1]) && near(u.Time, unit[2]), u)
	for i := range s.mu {
		require(t, near(s.mu[i], want.mu[i]), i)
	}
	require(t, nearVectors(s.pos, want.pos) && nearVectors(s.vel, want.vel), "state")
	e, err := Energy(s.mu, s.pos, s.vel, 0)
	require(t, err == nil && math.Abs(e+0.25) < 1e-13, e)
}

// Given a scaled system, when ToPhysical runs, then the center-of-mass start values return.
func TestUnitSystemRoundTrip(t *testing.T) {
	s, _, _ := unitsData(t)
	pos, vel := append([][3]float64(nil), s.pos...), append([][3]float64(nil), s.vel...)
	require(t, ToCenterOfMassFrame(s.mu, pos, vel) == nil, "frame")
	u, err := ToHenonHM86(s.mu, s.pos, s.vel)
	require(t, err == nil, err)
	require(t, u.ToPhysical(s.pos, s.vel) == nil, "to physical")
	require(t, nearVectors(s.pos, pos) && nearVectors(s.vel, vel), "round trip")
}

func TestHenonUnitsHM86(t *testing.T) {
	u, err := HenonUnitsHM86(2.0e30, 1.5e11, 6.6743e-11)
	want := math.Sqrt(1.5e11 * 1.5e11 * 1.5e11 / (6.6743e-11 * 2.0e30))
	require(t, err == nil && math.Abs(u.Time-want) <= 1e-14*want && u.Length == 1.5e11 && u.Mass == 2.0e30, u)
	w, err := HenonUnitsHM86[float32](1, 4, 1)
	require(t, err == nil && w.Time == 8, w)
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err = HenonUnitsHM86(bad, 1, 1)
		require(t, inputName(err) == "total_mass", err)
		_, err = HenonUnitsHM86(1, bad, 1)
		require(t, inputName(err) == "virial_radius", err)
		_, err = HenonUnitsHM86(1, 1, bad)
		require(t, inputName(err) == "g", err)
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
