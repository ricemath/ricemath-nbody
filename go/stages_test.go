package nbody

import (
	"errors"
	"math"
	"testing"
)

func TestKickAndDrift(t *testing.T) {
	v := [][3]float64{{1, 2, 3}, {}}
	Kick(v, [][3]float64{{2, 0, -2}, {1, 1, 1}}, 0.5)
	require(t, v[0] == [3]float64{2, 2, 2} && v[1] == [3]float64{0.5, 0.5, 0.5}, v)
	p := [][3]float32{{0, 1, 2}}
	Drift(p, [][3]float32{{4, 4, -4}}, 0.25)
	require(t, p[0] == [3]float32{1, 2, 1}, p)
}

func TestKickDriftShortSlices(t *testing.T) {
	for _, stage := range []func([][3]float64, [][3]float64, float64){Kick[float64], Drift[float64]} {
		v := [][3]float64{{1, 2, 3}, {4, 5, 6}}
		stage(v, [][3]float64{{2, 4, 6}}, -0.5)
		require(t, v[0] == [3]float64{} && v[1] == [3]float64{4, 5, 6}, v)
		stage(nil, v, 1)
		stage(v, nil, 1)
	}
}

func testSystemsReplay[T Float](t *testing.T) {
	t.Helper()
	sys := systems(t)
	require(t, len(sys) == 17, len(sys))
	for name, bodies := range sys {
		c := replayCase[T]{bodies: bodies}
		p, v := c.pos(), c.vel()
		want := flat(p, v)
		h := fromF64[T](-0.25)
		Kick(v, p, h)
		Drift(p, c.vel(), h)
		got := flat(p, v)
		for i, x := range got {
			body, component := i/6, i%3
			source := c.vel()[body][component]
			if i%6 >= 3 {
				source = c.pos()[body][component]
			}
			expected := want[i] + T(h*source)
			require(t, math.Float64bits(float64(x)) == math.Float64bits(float64(expected)) || (isNaN(x) && isNaN(expected)), name)
		}

	}
	t.Logf("systems replay: %d rows, float32=%v", len(sys), is32[T]())
}

func TestKickDriftSystemsReplay(t *testing.T) {
	testSystemsReplay[float64](t)
	testSystemsReplay[float32](t)
}

func TestFloatHelpers(t *testing.T) {
	type named32 float32
	require(t, is32[named32]() && epsilon[named32]() == 0x1p-23, "named width")
	z, nan := copysign(0.0, -1.0), math.NaN()
	require(t, math.Signbit(fmin(0.0, z)) && math.Signbit(fmax(0.0, z)), "signed zero")
	require(t, fmin(nan, 2) == 2 && isNaN(fmax(2, nan)), "NaN selection")
	// Exercise wrappers used by later rows without duplicating the standard library's tests.
	for _, f := range []func(float64) float64{abs[float64], round[float64], sqrt[float64], cbrt[float64], exp[float64], expM1[float64], ln[float64], ln1p[float64], sin[float64], cos[float64], tan[float64], asin[float64], acos[float64], atan[float64], sinh[float64], cosh[float64], tanh[float64], asinh[float64], atanh[float64]} {
		require(t, isFinite(f(0.5)), "finite wrapper")
	}
	require(t, hypot(3.0, 4) == 5 && atan2(0.0, 1) == 0, "binary wrappers")
}

func TestFloatChecks(t *testing.T) {
	nan := math.NaN()
	for _, tc := range []struct {
		got          error
		name, reason string
	}{
		{checkFinite("dt", nan), "dt", "must be finite"},
		{checkMu([]float64{}), "mu", "must hold at least one body"},
		{checkMu([]float64{-1}), "mu", "each value must be finite and at least 0"},
		{checkMu([]float64{nan}), "mu", "each value must be finite and at least 0"},
		{checkVectors("pos", [][3]float64{{nan, 0, 0}}, 2), "pos", "must have one entry for each body"},
		{checkVectors("vel", [][3]float64{{nan, 0, 0}}, 1), "vel", "each part must be finite"},
		{checkSoftening(nan), "softening", "must be finite"},
		{checkSoftening(-1.0), "softening", "must be at least 0"},
	} {
		var e *InvalidInputError
		require(t, errors.As(tc.got, &e) && e.Name == tc.name && e.Reason == tc.reason, tc.got)
	}
	for _, err := range []error{checkFinite("dt", -1e300), checkMu([]float32{0, 1}), checkVectors("pos", [][3]float32{{1, 2, 3}}, 1), checkLen("acc", 2, 2), checkSoftening(math.Copysign(0, -1))} {
		require(t, err == nil, err)
	}
}
