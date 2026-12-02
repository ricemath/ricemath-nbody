package nbody

import (
	"strings"
	"testing"
)

func TestAddSubScaleDotCrossNorm(t *testing.T) {
	a, b := [3]float64{1, 2, 3}, [3]float64{-2, 0.5, 4}
	require(t, Add(a, b) == [3]float64{-1, 2.5, 7} && Sub(a, b) == [3]float64{3, 1.5, -1} && Scale(2, a) == [3]float64{2, 4, 6}, "vector helpers")
	require(t, Dot(a, b) == 11 && Cross(a, b) == [3]float64{6.5, -10, 4.5} && Norm([3]float32{3, 4, 0}) == 5, "products")
	for _, x := range []float64{abs(-0.5), copysign(0.5, -1), round(0.5), cbrt(0.5), exp(0.5), expM1(0.5), ln(0.5), ln1p(0.5), sin(0.5), cos(0.5), tan(0.5), asin(0.5), acos(0.5), atan(0.5), sinh(0.5), cosh(0.5), tanh(0.5), asinh(0.5), atanh(0.5), hypot(3.0, 4), atan2(0.0, 1), fmin(0.0, 1), fmax(0.0, 1)} {
		require(t, isFinite(x), "finite float helper")
	}
	require(t, checkFinite("dt", 0.0) == nil && checkSoftening(0.0) == nil, "valid inputs")
}

func replayInvariant[T Float](c replayCase[T]) ([]T, error) {
	mu, v := c.mu(), c.vel()
	if err := checkMu(mu); err != nil {
		return nil, err
	}
	if err := checkVectors("vel", v, len(mu)); err != nil {
		return nil, err
	}
	var sum [3]T
	for i, m := range mu {
		sum = Add(sum, Scale(m, v[i]))
	}
	return sum[:], nil
}

func TestVectorReplay(t *testing.T) {
	for _, r := range []report{replay(t, "momentum", replayInvariant[float64]), replay(t, "momentum", replayInvariant[float32])} {
		require(t, r.rows == 28 && r.errorRows == 4 && r.xRows == 24, r)
	}
}

func TestReplayRejectsWrongResults(t *testing.T) {
	all := cases[float64](t)
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r, failures := replayRows(all, "momentum", func(c replayCase[float64]) ([]float64, error) {
			v, err := replayInvariant(c)
			for i := range v {
				v[i] *= factor
			}
			return v, err
		})
		require(t, r.rows > 0 && strings.HasPrefix(failures, "failed rows"), failures)
		t.Logf("rejected factor %.17g: %+v", factor, r)
	}
	_, missing := replayRows(all, "Add", replayInvariant[float64])
	require(t, strings.HasPrefix(missing, "failed rows"), missing)
}
