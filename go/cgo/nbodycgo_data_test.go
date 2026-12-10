//go:build cgo && ricemath_capi

package nbodycgo

import (
	"bytes"
	"errors"
	"math"
	"strings"
	"testing"

	nbody "ricemath.com/nbody"
	"ricemath.com/nbody/internal/fixture"
)

// later holds the 16 later functions, once from pure Go and once from the Rust binding.
type later[T nbody.Float] struct {
	Changeover, ChangeoverDerivative func(T, T) (T, error)
	MutualHill                       func(T, T, T, T, T) (T, error)
	Collision                        func([3]T, [3]T, [3]T, [3]T, T, T) (T, bool, error)
	Merge                            func(T, [3]T, [3]T, T, [3]T, [3]T) (T, [3]T, [3]T, error)
	Inertia                          func([]T, [][3]T) (T, error)
	InertiaRate                      func([]T, [][3]T, [][3]T) (T, error)
	Tensor                           func([]T, [][3]T) ([3][3]T, error)
	PairA, PairE                     func(T, [3]T, [3]T) (T, error)
	MinPeriod                        func([]T, [][3]T, [][3]T) (T, error)
	Kepler                           func(T, [3]T, [3]T, T) ([2][3]T, error)
	WH                               func([]T, [][3]T, [][3]T, [][3]T, [][3]T, [][3]T, T, uint32) error
	Comp                             func([]T, [][3]T, [][3]T, [][3]T, [][3]T, [][3]T, T, T, uint32) error
	Suzuki4, Suzuki6                 func([]T, [][3]T, [][3]T, [][3]T, T, T, uint32) error
}

func purePure[T nbody.Float]() later[T] {
	return later[T]{
		nbody.ChangeoverWeight[T], nbody.ChangeoverWeightDerivative[T], nbody.MutualHillRadius[T], nbody.LinearCollisionTime[T], nbody.MergePair[T],
		nbody.MomentOfInertia[T], nbody.MomentOfInertiaRate[T], nbody.InertiaTensor[T], nbody.PairSemiMajorAxis[T], nbody.PairEccentricity[T], nbody.MinPairPeriod[T],
		nbody.KeplerDrift[T], nbody.WisdomHolman[T], nbody.LeapfrogKdkCompensated[T], nbody.Suzuki4[T], nbody.Suzuki6[T],
	}
}

func rustLater64() later[float64] {
	return later[float64]{
		ChangeoverWeight, ChangeoverWeightDerivative, MutualHillRadius, LinearCollisionTime, MergePair, MomentOfInertia, MomentOfInertiaRate,
		InertiaTensor, PairSemiMajorAxis, PairEccentricity, MinPairPeriod, KeplerDrift, WisdomHolman, LeapfrogKdkCompensated, Suzuki4, Suzuki6,
	}
}

func rustLater32() later[float32] {
	return later[float32]{
		ChangeoverWeightF32, ChangeoverWeightDerivativeF32, MutualHillRadiusF32, LinearCollisionTimeF32, MergePairF32, MomentOfInertiaF32, MomentOfInertiaRateF32,
		InertiaTensorF32, PairSemiMajorAxisF32, PairEccentricityF32, MinPairPeriodF32, KeplerDriftF32, WisdomHolmanF32, LeapfrogKdkCompensatedF32, Suzuki4F32, Suzuki6F32,
	}
}

func same[T nbody.Float](a, b []T) bool {
	tol := 1e-12
	if _, ok := any(T(0)).(float32); ok {
		tol = 1e-5
	}
	for i := range a {
		x, y := float64(a[i]), float64(b[i])
		if math.IsNaN(x) != math.IsNaN(y) || (!math.IsNaN(x) && math.Abs(x-y) > tol*math.Max(1, math.Abs(x))) {
			return false
		}
	}
	return len(a) == len(b)
}

func agree[T nbody.Float](t *testing.T, what string, a, b []T, ea, eb error) {
	t.Helper()
	if (ea == nil) != (eb == nil) {
		t.Fatalf("%s: error differs: pure %v, cgo %v", what, ea, eb)
	}
	if ea == nil && !same(a, b) {
		t.Fatalf("%s: pure %v, cgo %v", what, a, b)
	}
}

func table(t *testing.T, name string) *fixture.Table {
	t.Helper()
	tab, err := fixture.Parse(bytes.NewReader(repoFile(t, "tests/data/"+name)))
	if err != nil {
		t.Fatal(err)
	}
	return tab
}

func list[T nbody.Float](t *testing.T, s string) []T {
	return nums[T](t, strings.ReplaceAll(s, ";", ","))
}

func v3[T nbody.Float](a []T, i int) [3]T { return [3]T{a[i], a[i+1], a[i+2]} }

func bodies[T nbody.Float](mu, pos, vel []T) ([]T, [][3]T, [][3]T) {
	p, v := make([][3]T, len(mu)), make([][3]T, len(mu))
	for i := range mu {
		p[i], v[i] = v3(pos, 3*i), v3(vel, 3*i)
	}
	return mu, p, v
}

func zeros[T nbody.Float](n int) [][3]T { return make([][3]T, n) }

func parityLater[T nbody.Float](t *testing.T, ref, got later[T], suffix string) {
	for _, row := range table(t, "changeover"+suffix+".tsv").Rows {
		a := list[T](t, row[2])
		var x, y T
		var ex, ey error
		switch row[0] {
		case "changeover_weight":
			x, ex = ref.Changeover(a[0], a[1])
			y, ey = got.Changeover(a[0], a[1])
		case "changeover_weight_derivative":
			x, ex = ref.ChangeoverDerivative(a[0], a[1])
			y, ey = got.ChangeoverDerivative(a[0], a[1])
		default:
			x, ex = ref.MutualHill(a[0], a[1], a[2], a[3], a[4])
			y, ey = got.MutualHill(a[0], a[1], a[2], a[3], a[4])
		}
		agree(t, row[0]+" "+row[1], []T{x}, []T{y}, ex, ey)
	}
	for _, row := range table(t, "collision"+suffix+".tsv").Rows {
		a := list[T](t, row[2])
		if row[0] == "merge_pair" {
			m1, p1, q1, e1 := ref.Merge(a[0], v3(a, 1), v3(a, 4), a[7], v3(a, 8), v3(a, 11))
			m2, p2, q2, e2 := got.Merge(a[0], v3(a, 1), v3(a, 4), a[7], v3(a, 8), v3(a, 11))
			agree(t, "merge_pair "+row[1], append(append([]T{m1}, p1[:]...), q1[:]...), append(append([]T{m2}, p2[:]...), q2[:]...), e1, e2)
			continue
		}
		t1, h1, e1 := ref.Collision(v3(a, 0), v3(a, 3), v3(a, 6), v3(a, 9), a[12], a[13])
		t2, h2, e2 := got.Collision(v3(a, 0), v3(a, 3), v3(a, 6), v3(a, 9), a[12], a[13])
		if h1 != h2 {
			t.Fatalf("collision %s: hit pure %v, cgo %v", row[1], h1, h2)
		}
		agree(t, "linear_collision_time "+row[1], []T{t1}, []T{t2}, e1, e2)
	}
}

func parityBodies[T nbody.Float](t *testing.T, ref, got later[T], suffix string) {
	for _, row := range table(t, "inertia"+suffix+".tsv").Rows {
		mu, pos, vel := bodies(list[T](t, row[2]), list[T](t, row[3]), list[T](t, row[4]))
		var x, y []T
		var ex, ey error
		switch row[0] {
		case "moment_of_inertia":
			a, e1 := ref.Inertia(mu, pos)
			b, e2 := got.Inertia(mu, pos)
			x, y, ex, ey = []T{a}, []T{b}, e1, e2
		case "moment_of_inertia_rate":
			a, e1 := ref.InertiaRate(mu, pos, vel)
			b, e2 := got.InertiaRate(mu, pos, vel)
			x, y, ex, ey = []T{a}, []T{b}, e1, e2
		default:
			a, e1 := ref.Tensor(mu, pos)
			b, e2 := got.Tensor(mu, pos)
			x, y, ex, ey = rows3(a), rows3(b), e1, e2
		}
		agree(t, row[0]+" "+row[1], x, y, ex, ey)
	}
	for _, row := range table(t, "pair_elements"+suffix+".tsv").Rows {
		mu, pos, vel := list[T](t, row[2]), list[T](t, row[3]), list[T](t, row[4])
		var a, b T
		var ea, eb error
		switch row[0] {
		case "pair_semi_major_axis":
			a, ea = ref.PairA(mu[0], v3(pos, 0), v3(vel, 0))
			b, eb = got.PairA(mu[0], v3(pos, 0), v3(vel, 0))
		case "pair_eccentricity":
			a, ea = ref.PairE(mu[0], v3(pos, 0), v3(vel, 0))
			b, eb = got.PairE(mu[0], v3(pos, 0), v3(vel, 0))
		default:
			m, p, v := bodies(mu, pos, vel)
			a, ea = ref.MinPeriod(m, p, v)
			b, eb = got.MinPeriod(m, p, v)
		}
		agree(t, row[0]+" "+row[1], []T{a}, []T{b}, ea, eb)
	}
}

func parityStepping[T nbody.Float](t *testing.T, ref, got later[T], suffix string) {
	for _, row := range table(t, "kepler_drift"+suffix+".tsv").Rows {
		a := list[T](t, row[2])
		x, e1 := ref.Kepler(a[0], v3(a, 1), v3(a, 4), a[7])
		y, e2 := got.Kepler(a[0], v3(a, 1), v3(a, 4), a[7])
		agree(t, "kepler_drift "+row[1], append(x[0][:], x[1][:]...), append(y[0][:], y[1][:]...), e1, e2)
	}
	for _, row := range table(t, "wisdom_holman"+suffix+".tsv").Rows {
		if row[2] == "-" {
			continue // an error row with no data
		}
		mu, pos, vel := bodies(list[T](t, row[2]), list[T](t, row[3]), list[T](t, row[4]))
		dt, steps := list[T](t, row[5])[0], uint32(list[T](t, row[6])[0])
		n := len(mu)
		p1, v1, p2, v2 := clone(pos), clone(vel), clone(pos), clone(vel)
		e1 := ref.WH(mu, p1, v1, zeros[T](n), zeros[T](n), zeros[T](n), dt, steps)
		e2 := got.WH(mu, p2, v2, zeros[T](n), zeros[T](n), zeros[T](n), dt, steps)
		agree(t, "wisdom_holman "+row[1], flatten(p1, v1), flatten(p2, v2), e1, e2)
	}
	for _, c := range []struct {
		file, fn string
		run      func(l later[T], mu []T, p, v [][3]T, a []T) error
	}{
		{"leapfrog_compensated", "leapfrog_kdk_compensated", func(l later[T], mu []T, p, v [][3]T, a []T) error {
			return l.Comp(mu, p, v, zeros[T](len(mu)), zeros[T](len(mu)), zeros[T](len(mu)), a[0], a[1], uint32(a[2]))
		}},
		{"suzuki", "suzuki4", func(l later[T], mu []T, p, v [][3]T, a []T) error {
			return l.Suzuki4(mu, p, v, zeros[T](len(mu)), a[0], a[1], uint32(a[2]))
		}},
		{"suzuki", "suzuki6", func(l later[T], mu []T, p, v [][3]T, a []T) error {
			return l.Suzuki6(mu, p, v, zeros[T](len(mu)), a[0], a[1], uint32(a[2]))
		}},
	} {
		systems := make(map[string][]T)
		for _, row := range readTable(t, "systems.tsv") {
			systems[row[0]] = nums[T](t, row[2])
		}
		seen := map[string]bool{}
		for _, row := range table(t, c.file+suffix+".tsv").Rows {
			key := row[0] + row[1]
			if row[0] != c.fn || seen[key] || row[4] != "0" {
				continue
			}
			seen[key] = true
			body := systems[row[3]]
			mu, pos, vel := make([]T, len(body)/7), make([]T, 0), make([]T, 0)
			for i := range mu {
				mu[i] = body[7*i]
				pos, vel = append(pos, body[7*i+1:7*i+4]...), append(vel, body[7*i+4:7*i+7]...)
			}
			_, p, v := bodies(mu, pos, vel)
			a := list[T](t, row[2])
			p1, v1, p2, v2 := clone(p), clone(v), clone(p), clone(v)
			e1, e2 := c.run(ref, mu, p1, v1, a), c.run(got, mu, p2, v2, a)
			agree(t, row[0]+" "+row[1], flatten(p1, v1), flatten(p2, v2), e1, e2)
		}
	}
}

// rows3 returns the 9 entries of a 3x3 tensor, row by row.
func rows3[T nbody.Float](m [3][3]T) []T {
	out := make([]T, 0, 9)
	for i := range m {
		out = append(out, m[i][:]...)
	}
	return out
}

func clone[T nbody.Float](s [][3]T) [][3]T { return append([][3]T(nil), s...) }

// Given the fixtures of tests/data, when each of the 16 later functions runs in pure Go and through cgo, then the two agree.
func TestLaterFunctionsAgreeWithPureGo(t *testing.T) {
	t.Run("float64", func(t *testing.T) {
		parityLater(t, purePure[float64](), rustLater64(), "")
		parityBodies(t, purePure[float64](), rustLater64(), "")
		parityStepping(t, purePure[float64](), rustLater64(), "")
	})
	t.Run("float32", func(t *testing.T) {
		parityLater(t, purePure[float32](), rustLater32(), "_f32")
		parityBodies(t, purePure[float32](), rustLater32(), "_f32")
		parityStepping(t, purePure[float32](), rustLater32(), "_f32")
	})
}

// Given invalid inputs for all 16 later functions, when cgo calls C, then each error retains its kind.
func invalidLater[T nbody.Float](t *testing.T, l later[T]) {
	t.Helper()
	z := [3]T{}
	mu := []T{-1}
	p, v := [][3]T{z}, [][3]T{z}
	cases := []struct {
		name string
		call func() error
	}{
		{"changeover_weight", func() error { _, err := l.Changeover(-1, 1); return err }},
		{"changeover_weight_derivative", func() error { _, err := l.ChangeoverDerivative(-1, 1); return err }},
		{"mutual_hill_radius", func() error { _, err := l.MutualHill(-1, 1, 1, 1, 1); return err }},
		{"linear_collision_time", func() error { _, _, err := l.Collision(z, z, z, z, -1, 1); return err }},
		{"merge_pair", func() error { _, _, _, err := l.Merge(-1, z, z, 1, z, z); return err }},
		{"moment_of_inertia", func() error { _, err := l.Inertia(mu, p); return err }},
		{"moment_of_inertia_rate", func() error { _, err := l.InertiaRate(mu, p, v); return err }},
		{"inertia_tensor", func() error { _, err := l.Tensor(mu, p); return err }},
		{"pair_semi_major_axis", func() error { _, err := l.PairA(-1, z, z); return err }},
		{"pair_eccentricity", func() error { _, err := l.PairE(-1, z, z); return err }},
		{"min_pair_period", func() error { _, err := l.MinPeriod(mu, p, v); return err }},
		{"kepler_drift", func() error { _, err := l.Kepler(-1, z, z, 1); return err }},
		{"wisdom_holman", func() error { return l.WH(mu, p, v, zeros[T](1), zeros[T](1), zeros[T](1), 1, 1) }},
		{"leapfrog_kdk_compensated", func() error { return l.Comp(mu, p, v, zeros[T](1), zeros[T](1), zeros[T](1), 0, 1, 1) }},
		{"suzuki4", func() error { return l.Suzuki4(mu, p, v, zeros[T](1), 0, 1, 1) }},
		{"suzuki6", func() error { return l.Suzuki6(mu, p, v, zeros[T](1), 0, 1, 1) }},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			err := c.call()
			if !errors.Is(err, nbody.ErrInvalidInput) {
				t.Fatalf("expected InvalidInput, got %v", err)
			}
			// Given an invalid-input row, when the kind is tested, then it is not the undefined-value kind.
			if errors.Is(err, nbody.ErrNoValue) {
				t.Fatalf("invalid input must not also be NoValue: %v", err)
			}
		})
	}
	// Given zero total mass, when cgo merges the pair, then C NoValue remains distinguishable.
	if _, _, _, err := l.Merge(0, z, z, 0, z, z); !errors.Is(err, nbody.ErrNoValue) {
		t.Fatalf("expected NoValue, got %v", err)
	}
}

func TestLaterFunctionErrorKinds(t *testing.T) {
	t.Run("float64", func(t *testing.T) { invalidLater(t, rustLater64()) })
	t.Run("float32", func(t *testing.T) { invalidLater(t, rustLater32()) })
}
