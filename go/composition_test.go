package nbody

import (
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

type compositionStep[T Float] func([]T, [][3]T, [][3]T, [][3]T, T, T, uint32) error

func compositionMethods[T Float]() map[string]compositionStep[T] {
	return map[string]compositionStep[T]{"yoshida4": Yoshida4[T], "triple_jump6": TripleJump6[T], "triple_jump8": TripleJump8[T], "suzuki4": Suzuki4[T], "suzuki6": Suzuki6[T]}
}

func compositionCase[T Float](step compositionStep[T], c replayCase[T]) ([]T, error) {
	p, v := c.pos(), c.vel()
	err := step(c.mu(), p, v, c.work(), c.arg(0), c.arg(1), c.steps(2))
	return flat(p, v), err
}

func suzukiCases[T Float](t *testing.T) []replayCase[T] {
	t.Helper()
	path := "../tests/data/" + choose(is32[T](), "suzuki_f32.tsv", "suzuki.tsv")
	data, err := os.ReadFile(filepath.Clean(path))
	require(t, err == nil, err)
	sys := make(map[string][][7]float64)
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "# system\t") {
			continue
		}
		parts := strings.Split(line, "\t")
		values := numbers(t, choose(parts[2] == "", "-", strings.TrimSuffix(parts[2], ",")))
		bodies := make([][7]float64, len(values)/7)
		for i := range bodies {
			copy(bodies[i][:], values[7*i:7*i+7])
		}
		sys[parts[1]] = bodies
	}
	tab, err := fixture.Read(path)
	require(t, err == nil, err)
	all := make([]replayCase[T], 0, len(tab.Rows))
	for _, r := range tab.Rows {
		index, err := strconv.Atoi(r[4])
		require(t, err == nil, err)
		bodies, ok := sys[r[3]]
		require(t, ok, r[3])
		c := replayCase[T]{r[0], r[1], r[3], r[5], numbers(t, r[2]), bodies, index, number(t, r[6]), number(t, r[7]), number(t, r[8]), number(t, r[9]), r[9] != "-"}
		if c.hasX {
			require(t, math.Abs(c.oracle-c.x) <= 0.05*c.scale+1e-300, c.label)
		}
		all = append(all, c)
	}
	return all
}

// Given both generated precisions, when composed, then every O/X and error row passes.
func testCompositionReplay[T Float](t *testing.T) {
	t.Helper()
	main, suzuki := cases[T](t), suzukiCases[T](t)
	for name, step := range compositionMethods[T]() {
		isSuzuki := strings.HasPrefix(name, "suzuki")
		all := choose(isSuzuki, suzuki, main)
		r, failures := replayRows(all, name, func(c replayCase[T]) ([]T, error) { return compositionCase(step, c) })
		require(t, failures == "", failures)
		require(t, r.rows == choose(isSuzuki, 816, 186) && r.errorRows == 12 && r.xRows > 0, r)
		t.Logf("%s float32=%v: %+v", name, is32[T](), r)
		p, v, a := [][3]T{{}}, [][3]T{{1, 1, 1}}, [][3]T{{}}
		require(t, step([]T{1}, p, v, a, 0, 1, 1) == nil, name)
		for _, x := range p[0] {
			require(t, abs(x-1) <= 4*epsilon[T](), p)
		}
	}
}

func TestYoshida4TripleJump6TripleJump8Suzuki4Suzuki6Replay(t *testing.T) {
	t.Run("float64", testCompositionReplay[float64])
	t.Run("float32", testCompositionReplay[float32])
}

// Given valid or invalid zero steps, when composed, then state bits are preserved.
func TestYoshida4TripleJump6TripleJump8Suzuki4Suzuki6FreeBodyAndZeroState(t *testing.T) {
	for name, step := range compositionMethods[float64]() {
		p, v, a := [][3]float64{{}}, [][3]float64{{1, -2, 0.5}}, [][3]float64{{}}
		require(t, step([]float64{1}, p, v, a, 0, 0.125, 10) == nil, name)
		for j, x := range [3]float64{1.25, -2.5, 0.625} {
			require(t, math.Abs(p[0][j]-x) <= 1e-13*math.Abs(x), p)
		}
		for _, c := range []struct {
			soft, dt float64
			steps    uint32
			want     string
		}{{0, 0, 5, ""}, {0, math.Copysign(0, -1), 5, ""}, {0, 0.1, 0, ""}, {-1, math.NaN(), 0, "InvalidInput:softening"}, {0, math.NaN(), 0, "InvalidInput:dt"}} {
			p, v, a := [][3]float64{{0.25, -0.5, math.Copysign(0, -1)}}, [][3]float64{{1, 0, -0.25}}, [][3]float64{{7, 7, 7}}
			before := append(flat(p, v), a[0][:]...)
			err := step([]float64{1}, p, v, a, c.soft, c.dt, c.steps)
			require(t, (c.want == "" && err == nil) || errorMatches(c.want, err), err)
			for i, x := range append(flat(p, v), a[0][:]...) {
				require(t, math.Float64bits(x) == math.Float64bits(before[i]), name)
			}
		}
		p, v, a = make([][3]float64, 2), make([][3]float64, 2), [][3]float64{{math.NaN(), 0, 0}, {}}
		require(t, step([]float64{1, 1}, p, v, a, 0, 0, 1) == nil, "zero dt skips force")
	}
}

func orbitError(t *testing.T, step compositionStep[float64], dt float64, n uint32) float64 {
	t.Helper()
	p, v, a := [][3]float64{{}, {1, 0, 0}}, [][3]float64{{}, {0, 1, 0}}, make([][3]float64, 2)
	require(t, step([]float64{1, 0}, p, v, a, 0, dt, n) == nil, "orbit")
	return Norm(Sub(p[1], [3]float64{math.Cos(2), math.Sin(2), 0}))
}

func TestYoshida4TripleJump6TripleJump8CircularOrbitOrder(t *testing.T) {
	for _, c := range []struct {
		name      string
		low, high float64
	}{{"yoshida4", 8, 32}, {"triple_jump6", 32, 128}, {"triple_jump8", 128, 512}} {
		step := compositionMethods[float64]()[c.name]
		ratio := orbitError(t, step, 0.25, 8) / orbitError(t, step, 0.125, 16)
		require(t, ratio >= c.low && ratio <= c.high, ratio)
	}
}

func compositionEnergyError(t *testing.T, step compositionStep[float64], dt float64, n uint32) float64 {
	t.Helper()
	mu, p, v := []float64{0.6, 0.4}, [][3]float64{{-0.4, 0, 0}, {0.6, 0, 0}}, [][3]float64{{0, -0.5, 0}, {0, 0.75, 0}}
	original := flat(p, v)
	initial, err := Energy(mu, p, v, 0)
	require(t, err == nil, err)
	a := make([][3]float64, 2)
	require(t, step(mu, p, v, a, 0, dt, n) == nil, "forward")
	final, err := Energy(mu, p, v, 0)
	require(t, err == nil, err)
	require(t, step(mu, p, v, a, 0, -dt, n) == nil, "reverse")
	for i, x := range flat(p, v) {
		require(t, math.Abs(x-original[i]) < 1e-12, "binary reversal")
	}
	return math.Abs(final - initial)
}

func TestYoshida4TripleJump6TripleJump8Suzuki4Suzuki6EnergyErrorOrderAndTimeReversal(t *testing.T) {
	for _, c := range []struct {
		name     string
		expected float64
	}{{"yoshida4", 16}, {"triple_jump6", 64}, {"triple_jump8", 256}, {"suzuki4", 16}, {"suzuki6", 64}} {
		step := compositionMethods[float64]()[c.name]
		ratio := compositionEnergyError(t, step, 0.2, 5) / compositionEnergyError(t, step, 0.1, 10)
		require(t, ratio >= c.expected/2 && ratio <= c.expected*2, ratio)
	}
}
