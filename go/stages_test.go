package nbody

import (
	"errors"
	"math"
	"testing"
)

func TestKickAndDrift(t *testing.T) {
	v := [][3]float64{{1, 2, 3}, {}}
	Kick(v, [][3]float64{{2, 0, -2}, {1, 1, 1}}, 0.5)
	if v[0] != [3]float64{2, 2, 2} || v[1] != [3]float64{0.5, 0.5, 0.5} {
		t.Fatal(v)
	}
	p := [][3]float32{{0, 1, 2}}
	Drift(p, [][3]float32{{4, 4, -4}}, 0.25)
	if p[0] != [3]float32{1, 2, 1} {
		t.Fatal(p)
	}
}

func TestKickDriftShortSlices(t *testing.T) {
	for _, stage := range []func([][3]float64, [][3]float64, float64){Kick[float64], Drift[float64]} {
		v := [][3]float64{{1, 2, 3}, {4, 5, 6}}
		stage(v, [][3]float64{{2, 4, 6}}, -0.5)
		if v[0] != [3]float64{} || v[1] != [3]float64{4, 5, 6} {
			t.Fatal(v)
		}
		stage(nil, v, 1)
		stage(v, nil, 1)
	}
}

func testSystemsReplay[T Float](t *testing.T) {
	t.Helper()
	sys := systems(t)
	if len(sys) != 17 {
		t.Fatalf("systems: %d", len(sys))
	}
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
			if math.Float64bits(float64(x)) != math.Float64bits(float64(expected)) && (!isNaN(x) || !isNaN(expected)) {
				t.Fatalf("%s component %d: %v != %v", name, i, x, expected)
			}
		}
		for i, a := range c.pos() {
			b := c.vel()[i]
			if Sub(Add(a, b), b) != a && isFinite(Norm(a)) && Norm(a) > 0 {
				// Cancellation is bounded by the scale of both inputs, including tiny systems.
				d := Norm(Sub(Sub(Add(a, b), b), a))
				if d > 8*epsilon[T]()*(Norm(a)+Norm(b)) {
					t.Fatalf("%s vector round trip", name)
				}
			}
		}
	}
	t.Logf("systems replay: %d rows, float32=%v", len(sys), is32[T]())
}

func TestKickDriftSystemsReplay(t *testing.T) {
	testSystemsReplay[float64](t)
	testSystemsReplay[float32](t)
}

func TestFloatHelpers(t *testing.T) {
	testFloatHelpers[float64](t)
	testFloatHelpers[float32](t)
	type named32 float32
	if !is32[named32]() || epsilon[named32]() != 0x1p-23 {
		t.Fatal("named float width")
	}
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		goFn      func(T) T
		reference func(float64) float64
	}{
		{abs[T], math.Abs},
		{round[T], math.Round},
		{sqrt[T], math.Sqrt},
		{cbrt[T], math.Cbrt},
		{exp[T], math.Exp},
		{exp_m1[T], math.Expm1},
		{ln[T], math.Log},
		{ln_1p[T], math.Log1p},
		{sin[T], math.Sin},
		{cos[T], math.Cos},
		{tan[T], math.Tan},
		{asin[T], math.Asin},
		{acos[T], math.Acos},
		{atan[T], math.Atan},
		{sinh[T], math.Sinh},
		{cosh[T], math.Cosh},
		{tanh[T], math.Tanh},
		{asinh[T], math.Asinh},
		{atanh[T], math.Atanh},
	} {
		for _, v := range []float64{math.Copysign(0, -1), -0.5, 0.5, 1e-30, math.Inf(1), math.NaN()} {
			x := fromF64[T](v)
			got, want := tc.goFn(x), fromF64[T](tc.reference(float64(x)))
			if math.Float64bits(float64(got)) != math.Float64bits(float64(want)) && (!isNaN(got) || !isNaN(want)) {
				t.Fatalf("wrapper: %v != %v", got, want)
			}
		}
	}
	negZero := copysign(T(0), T(-1))
	nan := fromF64[T](math.NaN())
	if !math.Signbit(float64(fmin(T(0), negZero))) || !math.Signbit(float64(fmax(T(0), negZero))) || fmin(nan, T(2)) != 2 || !isNaN(fmax(T(2), nan)) {
		t.Fatal("min/max selection")
	}
	if hypot(T(3), T(4)) != 5 || atan2(T(0), T(1)) != 0 || !isFinite(T(0)) || isFinite(nan) || isFinite(fromF64[T](math.Inf(1))) {
		t.Fatal("float helpers")
	}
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
		if !errors.As(tc.got, &e) || e.Name != tc.name || e.Reason != tc.reason {
			t.Fatalf("check: %v", tc.got)
		}
	}
	for _, err := range []error{checkFinite("dt", -1e300), checkMu([]float32{0, 1}), checkVectors("pos", [][3]float32{{1, 2, 3}}, 1), checkLen("acc", 2, 2), checkSoftening(math.Copysign(0, -1))} {
		if err != nil {
			t.Fatal(err)
		}
	}
}
