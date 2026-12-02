package nbody

import (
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
			expected := want[i] + T(h*want[i/6*6+(i%6+3)%6])
			require(t, math.Float64bits(float64(x)) == math.Float64bits(float64(expected)) || (isNaN(x) && isNaN(expected)), name)
		}
	}
	t.Logf("systems replay: %d rows, float32=%v", len(sys), is32[T]())
}

func TestKickDriftSystemsReplay(t *testing.T) {
	testSystemsReplay[float64](t)
	testSystemsReplay[float32](t)
}
