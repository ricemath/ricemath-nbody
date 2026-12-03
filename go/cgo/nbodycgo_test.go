//go:build cgo

package nbodycgo

import (
	"errors"
	"math"
	"strconv"
	"sync"
	"testing"

	nbody "github.com/ricemath/ricemath-nbody-rust/go"
	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

type sample[T nbody.Float] struct {
	row            []string
	mu             []T
	pos, vel, work [][3]T
	args           []T
}

func readTable(tb testing.TB, name string) [][]string {
	tb.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + name)
	if err != nil {
		tb.Fatal(err)
	}
	return table.Rows
}

func nums[T nbody.Float](tb testing.TB, text string) []T {
	tb.Helper()
	values, err := fixture.Floats(text, ",")
	if err != nil {
		tb.Fatal(err)
	}
	out := make([]T, len(values))
	for i, v := range values {
		out[i] = T(v)
	}
	return out
}

func samples[T nbody.Float](tb testing.TB, file string) []sample[T] {
	tb.Helper()
	systems := make(map[string][]T)
	for _, row := range readTable(tb, "systems.tsv") {
		systems[row[0]] = nums[T](tb, row[2])
	}
	rows := readTable(tb, file)
	all := make([]sample[T], 0, len(rows))
	for _, row := range rows {
		body := systems[row[3]]
		c := sample[T]{row: row, args: nums[T](tb, row[2]), mu: make([]T, len(body)/7), pos: make([][3]T, len(body)/7), vel: make([][3]T, len(body)/7), work: make([][3]T, len(body)/7)}
		for i := range c.mu {
			c.mu[i] = body[7*i]
			copy(c.pos[i][:], body[7*i+1:7*i+4])
			copy(c.vel[i][:], body[7*i+4:7*i+7])
		}
		for name, target := range map[string]*[][3]T{"short_pos": &c.pos, "short_vel": &c.vel, "short_acc": &c.work, "short_out": &c.work} {
			if row[1] == name && len(*target) > 0 {
				*target = (*target)[:len(*target)-1]
			}
		}
		all = append(all, c)
	}
	return all
}

func flatten[T nbody.Float](pos, vel [][3]T) []T {
	out := make([]T, 0, 3*(len(pos)+len(vel)))
	for i, p := range pos {
		out = append(out, p[:]...)
		if len(vel) > i {
			out = append(out, vel[i][:]...)
		}
	}
	return out
}

func (c sample[T]) arg(i int) T {
	if i >= len(c.args) {
		return T(math.NaN())
	}
	return c.args[i]
}
func (c sample[T]) vec(i int) [3]T { return [3]T{c.arg(i), c.arg(i + 1), c.arg(i + 2)} }

type api[T nbody.Float] struct {
	Accelerations                                                func([]T, [][3]T, T, [][3]T) error
	Energy, VirialRatio                                          func([]T, [][3]T, [][3]T, T) (T, error)
	Momentum                                                     func([]T, [][3]T) ([3]T, error)
	AngularMomentum                                              func([]T, [][3]T, [][3]T) ([3]T, error)
	CenterOfMass                                                 func([]T, [][3]T, [][3]T) ([2][3]T, error)
	ToCenterOfMassFrame                                          func([]T, [][3]T, [][3]T) error
	MinFreeFallTime                                              func([]T, [][3]T) (T, error)
	MinCrossingTime                                              func([][3]T, [][3]T) (T, error)
	HillRadius                                                   func(T, T, T, T) (T, error)
	ToJacobi, FromJacobi                                         func([]T, [][3]T, [][3]T, [][3]T, [][3]T) error
	ClosestPair                                                  func([][3]T) (int, int, T, error)
	LinearClosestApproach                                        func([3]T, [3]T, [3]T, [3]T, T) ([2]T, error)
	LeapfrogKdk, LeapfrogDkd, Yoshida4, TripleJump6, TripleJump8 func([]T, [][3]T, [][3]T, [][3]T, T, T, uint32) error
}

func pure64() api[float64] {
	return api[float64]{
		Accelerations:         nbody.Accelerations[float64],
		Energy:                nbody.Energy[float64],
		VirialRatio:           nbody.VirialRatio[float64],
		Momentum:              nbody.Momentum[float64],
		AngularMomentum:       nbody.AngularMomentum[float64],
		CenterOfMass:          nbody.CenterOfMass[float64],
		ToCenterOfMassFrame:   nbody.ToCenterOfMassFrame[float64],
		MinFreeFallTime:       nbody.MinFreeFallTime[float64],
		MinCrossingTime:       nbody.MinCrossingTime[float64],
		HillRadius:            nbody.HillRadius[float64],
		ToJacobi:              nbody.ToJacobi[float64],
		FromJacobi:            nbody.FromJacobi[float64],
		ClosestPair:           nbody.ClosestPair[float64],
		LinearClosestApproach: nbody.LinearClosestApproach[float64],
		LeapfrogKdk:           nbody.LeapfrogKdk[float64],
		LeapfrogDkd:           nbody.LeapfrogDkd[float64],
		Yoshida4:              nbody.Yoshida4[float64],
		TripleJump6:           nbody.TripleJump6[float64],
		TripleJump8:           nbody.TripleJump8[float64],
	}
}

func pure32() api[float32] {
	return api[float32]{
		Accelerations:         nbody.Accelerations[float32],
		Energy:                nbody.Energy[float32],
		VirialRatio:           nbody.VirialRatio[float32],
		Momentum:              nbody.Momentum[float32],
		AngularMomentum:       nbody.AngularMomentum[float32],
		CenterOfMass:          nbody.CenterOfMass[float32],
		ToCenterOfMassFrame:   nbody.ToCenterOfMassFrame[float32],
		MinFreeFallTime:       nbody.MinFreeFallTime[float32],
		MinCrossingTime:       nbody.MinCrossingTime[float32],
		HillRadius:            nbody.HillRadius[float32],
		ToJacobi:              nbody.ToJacobi[float32],
		FromJacobi:            nbody.FromJacobi[float32],
		ClosestPair:           nbody.ClosestPair[float32],
		LinearClosestApproach: nbody.LinearClosestApproach[float32],
		LeapfrogKdk:           nbody.LeapfrogKdk[float32],
		LeapfrogDkd:           nbody.LeapfrogDkd[float32],
		Yoshida4:              nbody.Yoshida4[float32],
		TripleJump6:           nbody.TripleJump6[float32],
		TripleJump8:           nbody.TripleJump8[float32],
	}
}

func rust64() api[float64] {
	return api[float64]{
		Accelerations:         Accelerations,
		Energy:                Energy,
		VirialRatio:           VirialRatio,
		Momentum:              Momentum,
		AngularMomentum:       AngularMomentum,
		CenterOfMass:          CenterOfMass,
		ToCenterOfMassFrame:   ToCenterOfMassFrame,
		MinFreeFallTime:       MinFreeFallTime,
		MinCrossingTime:       MinCrossingTime,
		HillRadius:            HillRadius,
		ToJacobi:              ToJacobi,
		FromJacobi:            FromJacobi,
		ClosestPair:           ClosestPair,
		LinearClosestApproach: LinearClosestApproach,
		LeapfrogKdk:           LeapfrogKdk,
		LeapfrogDkd:           LeapfrogDkd,
		Yoshida4:              Yoshida4,
		TripleJump6:           TripleJump6,
		TripleJump8:           TripleJump8,
	}
}

func rust32() api[float32] {
	return api[float32]{
		Accelerations:         AccelerationsF32,
		Energy:                EnergyF32,
		VirialRatio:           VirialRatioF32,
		Momentum:              MomentumF32,
		AngularMomentum:       AngularMomentumF32,
		CenterOfMass:          CenterOfMassF32,
		ToCenterOfMassFrame:   ToCenterOfMassFrameF32,
		MinFreeFallTime:       MinFreeFallTimeF32,
		MinCrossingTime:       MinCrossingTimeF32,
		HillRadius:            HillRadiusF32,
		ToJacobi:              ToJacobiF32,
		FromJacobi:            FromJacobiF32,
		ClosestPair:           ClosestPairF32,
		LinearClosestApproach: LinearClosestApproachF32,
		LeapfrogKdk:           LeapfrogKdkF32,
		LeapfrogDkd:           LeapfrogDkdF32,
		Yoshida4:              Yoshida4F32,
		TripleJump6:           TripleJump6F32,
		TripleJump8:           TripleJump8F32,
	}
}

func evaluate[T nbody.Float](c sample[T], a api[T]) ([]T, error) {
	// Every evaluation owns its mutable arrays, including after an error.
	p, v, w := append([][3]T(nil), c.pos...), append([][3]T(nil), c.vel...), append([][3]T(nil), c.work...)
	switch c.row[0] {
	case "accelerations":
		err := a.Accelerations(c.mu, p, c.arg(0), w)
		return flatten(w, nil), err
	case "energy", "virial_ratio", "min_free_fall_time", "min_crossing_time", "hill_radius":
		y, err := scalar(c, a, p, v)
		return []T{y}, err
	case "momentum":
		y, err := a.Momentum(c.mu, v)
		return y[:], err
	case "angular_momentum":
		y, err := a.AngularMomentum(c.mu, p, v)
		return y[:], err
	case "center_of_mass":
		y, err := a.CenterOfMass(c.mu, p, v)
		return append(y[0][:], y[1][:]...), err
	case "to_center_of_mass_frame":
		err := a.ToCenterOfMassFrame(c.mu, p, v)
		return flatten(p, v), err
	case "closest_pair":
		i, j, y, err := a.ClosestPair(p)
		return []T{T(i), T(j), y}, err
	case "linear_closest_approach":
		y, err := a.LinearClosestApproach(c.vec(0), c.vec(3), c.vec(6), c.vec(9), c.arg(12))
		return y[:], err
	case "to_jacobi", "from_jacobi":
		f := a.ToJacobi
		if c.row[0] == "from_jacobi" {
			f = a.FromJacobi
		}
		outV := make([][3]T, len(c.mu))
		err := f(c.mu, p, v, w, outV)
		return flatten(w, outV), err
	default:
		f := map[string]func([]T, [][3]T, [][3]T, [][3]T, T, T, uint32) error{
			"leapfrog_kdk": a.LeapfrogKdk, "leapfrog_dkd": a.LeapfrogDkd, "yoshida4": a.Yoshida4, "triple_jump6": a.TripleJump6, "triple_jump8": a.TripleJump8,
		}[c.row[0]]
		if f == nil {
			panic("uncovered function " + c.row[0])
		}
		err := f(c.mu, p, v, w, c.arg(0), c.arg(1), uint32(c.arg(2)))
		return flatten(p, v), err
	}
}

func scalar[T nbody.Float](c sample[T], a api[T], p, v [][3]T) (T, error) {
	switch c.row[0] {
	case "energy", "virial_ratio":
		f := a.Energy
		if c.row[0] == "virial_ratio" {
			f = a.VirialRatio
		}
		y, err := f(c.mu, p, v, c.arg(0))
		return y, err
	case "min_free_fall_time":
		y, err := a.MinFreeFallTime(c.mu, p)
		return y, err
	case "min_crossing_time":
		y, err := a.MinCrossingTime(p, v)
		return y, err
	default:
		y, err := a.HillRadius(c.arg(0), c.arg(1), c.arg(2), c.arg(3))
		return y, err
	}
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *nbody.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	var noValue *nbody.NoValueError
	if errors.As(err, &noValue) {
		return "NoValue"
	}
	return err.Error()
}

// Given every fixture row, when both implementations run, then typed errors and oracle bounds agree.
func agreement[T nbody.Float](t *testing.T, file string, pure, rust api[T], eps float64) {
	t.Helper()
	equal, values, errorRows := 0, 0, 0
	seen := make(map[string]bool)
	for _, c := range samples[T](t, file) {
		seen[c.row[0]] = true
		goValues, goErr := evaluate(c, pure)
		cValues, cErr := evaluate(c, rust)
		if errorKind(goErr) != c.row[5] || errorKind(cErr) != c.row[5] {
			t.Fatalf("%s: expected %s, Go %v, cgo %v", c.row[:6], c.row[5], goErr, cErr)
		}
		if goErr != nil {
			errorRows++
			continue
		}
		i, err := strconv.Atoi(c.row[4])
		if err != nil || i < 0 || i >= len(goValues) || i >= len(cValues) {
			t.Fatal("missing component", c.row)
		}
		ref, scale, k := nums[float64](t, c.row[6])[0], nums[float64](t, c.row[7])[0], nums[float64](t, c.row[8])[0]
		x, y, bound := float64(goValues[i]), float64(cValues[i]), k*eps*scale
		if !(math.Abs(x-ref) <= bound && math.Abs(y-ref) <= bound && math.Abs(x-y) <= 2*bound) {
			t.Fatalf("%s: Go %.17g cgo %.17g oracle %.17g bound %g", c.row[:6], x, y, ref, bound)
		}
		values++
		if math.Float64bits(x) == math.Float64bits(y) {
			equal++
		}
	}
	if len(seen) != 19 || errorRows == 0 {
		t.Fatal("missing function or error coverage", seen)
	}
	t.Logf("%s: %d/%d value rows equal bits; %d error rows; %d functions", file, equal, values, errorRows, len(seen))
}

func TestAgreement(t *testing.T) {
	t.Run("float64", func(t *testing.T) { agreement(t, "cases.tsv", pure64(), rust64(), 0x1p-52) })
	t.Run("float32", func(t *testing.T) { agreement(t, "cases_f32.tsv", pure32(), rust32(), 0x1p-23) })
}

// Given eight concurrent callers with separate inputs, when valid and invalid calls mix, then each result belongs to its call.
func TestConcurrentDetails(t *testing.T) {
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			<-start
			for j := range 100 {
				args := [4]float64{float64(i + 1), 0.1, float64(j + 1), 10}
				if i%2 == 0 {
					args[(i/2)%4] = math.NaN()
				}
				want, we := nbody.HillRadius(args[0], args[1], args[2], args[3])
				got, ge := HillRadius(args[0], args[1], args[2], args[3])
				if errorKind(we) != errorKind(ge) || (we == nil && math.Abs(got-want) > 16*0x1p-52*math.Abs(want)) {
					t.Errorf("caller %d: Go %g %v, cgo %g %v", i, want, we, got, ge)
				}
			}
		}()
	}
	close(start)
	wg.Wait()
}

func benchmark(b *testing.B, name string, a api[float64]) {
	b.Helper()
	for _, c := range samples[float64](b, "cases.tsv") {
		if c.row[0] != name || c.row[5] != "-" {
			continue
		}
		// Parse outside timing; restore caller arrays so iterations use the same system.
		p, v := make([][3]float64, len(c.pos)), make([][3]float64, len(c.vel))
		b.ResetTimer()
		for range b.N {
			copy(p, c.pos)
			copy(v, c.vel)
			var err error
			if name == "accelerations" {
				err = a.Accelerations(c.mu, p, c.arg(0), c.work)
			} else {
				err = a.LeapfrogKdk(c.mu, p, v, c.work, c.arg(0), c.arg(1), uint32(c.arg(2)))
			}
			if err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no good fixture row")
}

func BenchmarkAccelerationsGo(b *testing.B)  { benchmark(b, "accelerations", pure64()) }
func BenchmarkAccelerationsCgo(b *testing.B) { benchmark(b, "accelerations", rust64()) }
func BenchmarkLeapfrogKdkGo(b *testing.B)    { benchmark(b, "leapfrog_kdk", pure64()) }
func BenchmarkLeapfrogKdkCgo(b *testing.B)   { benchmark(b, "leapfrog_kdk", rust64()) }
