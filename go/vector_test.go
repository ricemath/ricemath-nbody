package nbody

import (
	"math"
	"strings"
	"testing"
)

func TestAddSubScaleDotCrossNorm(t *testing.T) {
	a, b := [3]float64{1, 2, 3}, [3]float64{-2, 0.5, 4}
	if Add(a, b) != [3]float64{-1, 2.5, 7} || Sub(a, b) != [3]float64{3, 1.5, -1} || Scale(2, a) != [3]float64{2, 4, 6} {
		t.Fatal("vector helpers")
	}
	if Dot(a, b) != 11 || Cross(a, b) != [3]float64{6.5, -10, 4.5} || Norm([3]float32{3, 4, 0}) != 5 {
		t.Fatal("products")
	}
	if !math.IsInf(Norm([3]float64{math.MaxFloat64, 0, 0}), 1) || !math.IsNaN(Dot([3]float64{math.NaN(), 0, 0}, b)) {
		t.Fatal("unchecked arithmetic")
	}
}

// replayInvariant assembles reference quantities from this row's vector helpers;
// it is test code, not the public invariants port assigned to a later row.
func replayInvariant[T Float](c replayCase[T]) ([]T, error) {
	mu, p, v := c.mu(), c.pos(), c.vel()
	if err := checkMu(mu); err != nil {
		return nil, err
	}
	if c.function == "angular_momentum" {
		if err := checkVectors("pos", p, len(mu)); err != nil {
			return nil, err
		}
	}
	if err := checkVectors("vel", v, len(mu)); err != nil {
		return nil, err
	}
	var sum [3]T
	for i, m := range mu {
		term := v[i]
		if c.function == "angular_momentum" {
			term = Cross(p[i], term)
		}
		sum = Add(sum, Scale(m, term))
	}
	return sum[:], nil
}

func testVectorReplay[T Float](t *testing.T) {
	t.Helper()
	for _, name := range []string{"momentum", "angular_momentum"} {
		r := replay(t, name, replayInvariant[T])
		if r.rows == 0 || r.errorRows == 0 || r.xRows == 0 {
			t.Fatalf("incomplete report %+v", r)
		}
	}
}

func TestVectorReplay(t *testing.T) {
	testVectorReplay[float64](t)
	testVectorReplay[float32](t)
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
		if r.rows == 0 || !strings.HasPrefix(failures, "failed rows") {
			t.Fatal("perturbation accepted", r, failures)
		}
		t.Logf("rejected factor %.17g: %+v", factor, r)
	}
	_, missing := replayRows(all, "Add", replayInvariant[float64])
	if !strings.HasPrefix(missing, "failed rows") {
		t.Fatal("missing function accepted")
	}
	for _, f := range []func(replayCase[float64]) ([]float64, error){
		func(replayCase[float64]) ([]float64, error) { return nil, nil },
		func(replayCase[float64]) ([]float64, error) { return []float64{math.NaN(), math.Inf(1), 0}, nil },
		func(replayCase[float64]) ([]float64, error) { return nil, &NoValueError{"wrong error"} },
	} {
		_, failures := replayRows(all, "momentum", f)
		if !strings.HasPrefix(failures, "failed rows") {
			t.Fatal("bad result accepted")
		}
	}
}
