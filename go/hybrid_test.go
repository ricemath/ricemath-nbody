package nbody

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func hybridWork[T Float](n int) HybridWork[T] {
	return HybridWork[T]{Q: make([][3]T, n), V: make([][3]T, n), Close: make([]bool, n)}
}

// hybridError integrates the reference case to t=6 and returns the largest coordinate error;
// levels==255 selects HybridC99.
func hybridError[T Float](t *testing.T, levels uint8, steps uint32, rc float64) float64 {
	t.Helper()
	var mu []T
	var pos, vel [][3]T
	var want [][]float64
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
		mu, want = append(mu, T(x[1])), append(want, x[6:10])
		pos, vel = append(pos, [3]T{T(x[2]), T(x[3]), 0}), append(vel, [3]T{T(x[4]), T(x[5]), 0})
	}
	n, dt := len(mu), T(6/float64(steps))
	r, w := slices.Repeat([]T{T(rc)}, n), hybridWork[T](n)
	var err error
	if levels == 255 {
		err = HybridC99(mu, pos, vel, r, w, dt, steps, 8)
	} else {
		err = HybridDLL98(mu, pos, vel, r, w, dt, steps, Shells[T]{levels, 3, 0.5})
	}
	require(t, err == nil, err)
	worst := 0.0
	for i, x := range want {
		got := []float64{float64(pos[i][0]), float64(pos[i][1]), float64(vel[i][0]), float64(vel[i][1])}
		for k := range got {
			worst = math.Max(worst, math.Abs(got[k]-x[k]))
		}
	}
	return worst
}

// Given an encounter at 0.02, when each method switches, then it matches the reference and beats no switching.
func TestHybridMatchesReference(t *testing.T) {
	plain := hybridError[float64](t, 0, 60, 0.08)
	for _, levels := range []uint8{255, 4} {
		coarse, fine := hybridError[float64](t, levels, 60, 0.08), hybridError[float64](t, levels, 240, 0.08)
		require(t, coarse < 5e-5 && 3*coarse < plain && fine < 3e-6 && fine < coarse/2, [3]float64{plain, coarse, fine})
		require(t, hybridError[float32](t, levels, 60, 0.08) < 1e-4, levels)
	}
}

// Given bad arguments, when either integrator runs, then the first bad name is reported; zero steps keep the state.
func TestHybridErrors(t *testing.T) {
	mu, rc := []float64{1, 1e-5}, []float64{0.1, 0.1}
	pos, vel := [][3]float64{{}, {1, 0, 0}}, [][3]float64{{}, {0, 1, 0}}
	start := pos[1]
	w := func() HybridWork[float64] { return hybridWork[float64](2) }
	c99 := func(r []float64, dt float64, steps, sub uint32) error {
		return HybridC99(mu, pos, vel, r, w(), dt, steps, sub)
	}
	sh := func(l, n uint8, r float64) error {
		return HybridDLL98(mu, pos, vel, rc, w(), 0.1, 1, Shells[float64]{l, n, r})
	}
	for want, err := range map[string]error{
		"r_crit": c99([]float64{0, 0}, 0.1, 1, 8), "dt": c99(rc, math.NaN(), 1, 8), "substeps": c99(rc, 0.1, 1, 0),
		"levels": sh(9, 3, 0.5), "ratio": sh(2, 3, 1),
	} {
		var e *InvalidInputError
		require(t, errors.As(err, &e) && e.Name == want, want)
	}
	require(t, sh(2, 0, 0.5) != nil && c99(rc, 0.1, 0, 8) == nil && pos[1] == start, pos)
}
