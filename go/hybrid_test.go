package nbody

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"
)

type hybridCase[T Float] struct {
	mu       []T
	pos, vel [][3]T
	want     [][4]float64
}

func hybridData[T Float](t *testing.T) hybridCase[T] {
	t.Helper()
	var c hybridCase[T]
	for _, line := range strings.Split(string(repoFile(t, "tests/data/hybrid.tsv")), "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		var x []float64
		for _, v := range strings.Split(line, "\t") {
			f, err := strconv.ParseFloat(v, 64)
			require(t, err == nil, err)
			x = append(x, f)
		}
		c.mu = append(c.mu, T(x[1]))
		c.pos = append(c.pos, [3]T{T(x[2]), T(x[3]), 0})
		c.vel = append(c.vel, [3]T{T(x[4]), T(x[5]), 0})
		c.want = append(c.want, [4]float64(x[6:10]))
	}
	return c
}

// noSwitch selects HybridC99 in hybridError.
const noSwitch uint8 = 255

func hybridWork[T Float](n int) HybridWork[T] {
	return HybridWork[T]{Q: make([][3]T, n), V: make([][3]T, n), Close: make([]bool, n)}
}

// hybridError integrates to t=6 and returns the largest coordinate error; levels==noSwitch selects HybridC99.
func hybridError[T Float](t *testing.T, levels uint8, steps uint32, rc float64) float64 {
	t.Helper()
	c := hybridData[T](t)
	n := len(c.mu)
	r := slices.Repeat([]T{T(rc)}, n)
	dt := T(6 / float64(steps))
	var err error
	if levels == noSwitch {
		err = HybridC99(c.mu, c.pos, c.vel, r, hybridWork[T](n), dt, steps, 8)
	} else {
		err = HybridDLL98(c.mu, c.pos, c.vel, r, hybridWork[T](n), dt, steps, Shells[T]{levels, 3, 0.5})
	}
	require(t, err == nil, err)
	worst := 0.0
	for i, w := range c.want {
		got := [4]float64{float64(c.pos[i][0]), float64(c.pos[i][1]), float64(c.vel[i][0]), float64(c.vel[i][1])}
		for k := range got {
			worst = math.Max(worst, math.Abs(got[k]-w[k]))
		}
	}
	return worst
}

// Given an encounter at 0.02, when each method switches, then it matches the reference and beats no switching.
func TestHybridMatchesReference(t *testing.T) {
	plain := hybridError[float64](t, 0, 60, 0.08)
	for _, levels := range []uint8{noSwitch, 4} {
		coarse, fine := hybridError[float64](t, levels, 60, 0.08), hybridError[float64](t, levels, 240, 0.08)
		require(t, coarse < 5e-5 && 3*coarse < plain && fine < 3e-6 && fine < coarse/2, [3]float64{plain, coarse, fine})
	}
}

// Given float32, when each method runs, then the error stays below 1e-4.
func TestHybridFloat32(t *testing.T) {
	for _, levels := range []uint8{noSwitch, 4} {
		e := hybridError[float32](t, levels, 60, 0.08)
		require(t, e < 1e-4, e)
	}
}

// Given bad arguments, when either integrator runs, then the first bad name is reported; zero steps keep the state.
func TestHybridErrors(t *testing.T) {
	mu := []float64{1, 1e-5}
	pos, vel := [][3]float64{{}, {1, 0, 0}}, [][3]float64{{}, {0, 1, 0}}
	start := [][3]float64{pos[0], pos[1]}
	rc := []float64{0.1, 0.1}
	name := func(err error) string {
		var e *InvalidInputError
		require(t, errors.As(err, &e), err)
		return e.Name
	}
	w := func() HybridWork[float64] { return hybridWork[float64](2) }
	require(t, name(HybridC99(mu, pos, vel, []float64{0, 0}, w(), 0.1, 1, 8)) == "r_crit", nil)
	require(t, name(HybridC99(mu, pos, vel, rc, w(), math.NaN(), 1, 8)) == "dt", nil)
	require(t, name(HybridC99(mu, pos, vel, rc, w(), 0.1, 1, 0)) == "substeps", nil)
	for _, s := range []struct {
		shells Shells[float64]
		want   string
	}{{Shells[float64]{9, 3, 0.5}, "levels"}, {Shells[float64]{2, 0, 0.5}, "substeps"}, {Shells[float64]{2, 3, 1}, "ratio"}} {
		require(t, name(HybridDLL98(mu, pos, vel, rc, w(), 0.1, 1, s.shells)) == s.want, s)
	}
	require(t, HybridC99(mu, pos, vel, rc, w(), 0.1, 0, 8) == nil && pos[1] == start[1], pos)
}
