package nbody

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

func encounterCase[T Float](c replayCase[T]) ([]T, error) {
	switch c.function {
	case "closest_pair":
		i, j, d, err := ClosestPair(c.pos())
		return []T{T(i), T(j), d}, err
	case "linear_closest_approach":
		v, err := LinearClosestApproach(c.vec3(0), c.vec3(3), c.vec3(6), c.vec3(9), c.arg(12))
		return v[:], err
	case "changeover_weight":
		v, err := ChangeoverWeight(c.arg(0), c.arg(1))
		return []T{v}, err
	case "changeover_weight_derivative":
		v, err := ChangeoverWeightDerivative(c.arg(0), c.arg(1))
		return []T{v}, err
	case "mutual_hill_radius":
		v, err := MutualHillRadius(c.arg(0), c.arg(1), c.arg(2), c.arg(3), c.arg(4))
		return []T{v}, err
	case "linear_collision_time":
		v, hit, err := LinearCollisionTime(c.vec3(0), c.vec3(3), c.vec3(6), c.vec3(9), c.arg(12), c.arg(13))
		if !hit && err == nil {
			return nil, nil
		}
		return []T{v}, err
	case "merge_pair":
		m, r, v, err := MergePair(c.arg(0), c.vec3(1), c.vec3(4), c.arg(7), c.vec3(8), c.vec3(11))
		return append([]T{m}, append(r[:], v[:]...)...), err
	}
	panic("unknown encounter function")
}

func testEncounterReplay[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []string{"closest_pair", "linear_closest_approach"} {
		r := replay(t, f, encounterCase[T])
		expectedErrors := choose(f == "closest_pair", 3, 6)
		require(t, r.rows == 24 && r.errorRows == expectedErrors && r.xRows > 0, r)
	}
}

func TestClosestPairLinearClosestApproachReplay(t *testing.T) {
	testEncounterReplay[float64](t)
	testEncounterReplay[float32](t)
}

func testEncounterData[T Float](t *testing.T) {
	t.Helper()
	suffix := choose(is32[T](), "_f32.tsv", ".tsv")
	for _, name := range []string{"changeover", "collision"} {
		tab, err := fixture.Read("../tests/data/" + name + suffix)
		require(t, err == nil, err)
		var r report
		for _, row := range tab.Rows {
			c := replayCase[T]{function: row[0], label: row[1], args: numbers(t, row[2])}
			got, callErr := encounterCase(c)
			r.rows++
			if row[3] != "-" {
				r.errorRows++
				require(t, errorMatches(row[3], callErr), row)
				continue
			}
			require(t, callErr == nil, callErr)
			if row[4] == "none" {
				require(t, len(got) == 0, row)
				continue
			}
			require(t, len(got) > 0, row)
			oracle := number(t, row[4])
			scale, k := math.Max(1, math.Abs(oracle)), 4.0
			if name == "changeover" {
				scale, k = number(t, row[5]), number(t, row[6])
			}
			bound := k * float64(epsilon[T]()) * scale
			delta := math.Abs(float64(got[0]) - oracle)
			require(t, delta <= bound, row)
			if scale > 0 {
				r.worst = math.Max(r.worst, delta/(float64(epsilon[T]())*scale))
			}
			if name == "changeover" && row[7] != "-" {
				r.xRows++
				x := number(t, row[7])
				require(t, math.Abs(float64(got[0])-x) <= bound+math.Abs(x-oracle), row)
			}
		}
		require(t, r.rows == choose(name == "changeover", 254, 6), r)
		if name == "changeover" {
			require(t, r.errorRows == 98, r)
		}
		t.Logf("%s float32=%v: %+v", name, is32[T](), r)
	}
}

func TestChangeoverWeightDerivativeMutualHillRadiusLinearCollisionTimeMergePairFixtures(t *testing.T) {
	testEncounterData[float64](t)
	testEncounterData[float32](t)
}

func testChangeoverProperties[T Float](t *testing.T) {
	t.Helper()
	eps := epsilon[T]()
	for i := 0; i <= 10; i++ {
		y := T(i) / 10
		r := T(0.1) + T(T(0.9)*y)
		k, err := ChangeoverWeight(r, T(1))
		require(t, err == nil && k >= 0 && k <= 1, k)
		if i > 0 {
			prev, e := ChangeoverWeight(T(0.1)+T(T(T(0.9)*T(i-1))/10), T(1))
			require(t, e == nil && k >= prev, k)
		}
		other, e := ChangeoverWeight(T(0.1)+T(T(0.9)*(1-y)), T(1))
		require(t, e == nil && abs(k+other-1) <= 8*eps, other)
	}
	for _, r := range []T{0.1, 1} {
		k, err := ChangeoverWeight(r, T(1))
		require(t, err == nil && k == choose(r < 1, T(0), T(1)), k)
		d, err := ChangeoverWeightDerivative(r, T(1))
		require(t, err == nil && d == 0, d)
	}
	if !is32[T]() {
		for _, x := range []T{0.15, 0.23, 0.37, 0.5, 0.62, 0.77, 0.84, 0.91, 0.97} {
			h := T(1e-4)
			hi, e1 := ChangeoverWeight(x+h, T(1))
			lo, e2 := ChangeoverWeight(x-h, T(1))
			d, e3 := ChangeoverWeightDerivative(x, T(1))
			require(t, e1 == nil && e2 == nil && e3 == nil && abs(d-(hi-lo)/(2*h)) <= T(1e-6)*fmax(abs(d), 1), x)
		}
	}
	a, err := MutualHillRadius(T(4), T(4), T(2), T(0), T(3))
	b := cbrt(T(2)/9) * 4
	require(t, err == nil && abs(a-b) <= 4*eps*abs(b), a)
}

func TestChangeoverWeightDerivativeMutualHillRadiusProperties(t *testing.T) {
	testChangeoverProperties[float64](t)
	testChangeoverProperties[float32](t)
}

func testPathProperties[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "linear_closest_approach", func(c replayCase[T]) ([]T, error) {
		result, err := LinearClosestApproach(c.vec3(0), c.vec3(3), c.vec3(6), c.vec3(9), c.arg(12))
		if err != nil {
			return nil, err
		}
		swapped, err := LinearClosestApproach(c.vec3(6), c.vec3(9), c.vec3(0), c.vec3(3), c.arg(12))
		require(t, err == nil, err)
		eps := float64(epsilon[T]())
		for i, a := range result {
			require(t, abs(a-swapped[i]) <= 4*epsilon[T]()*fmax(abs(a), abs(swapped[i])), c.label)
		}
		require(t, result[0] >= 0 && result[0] <= c.arg(12), c.label)
		var start, end float64
		for i := 0; i < 3; i++ {
			a, b := float64(c.vec3(6)[i]), float64(c.vec3(0)[i])
			v, w, dt := float64(c.vec3(9)[i]), float64(c.vec3(3)[i]), float64(c.arg(12))
			start += (a - b) * (a - b)
			z := a + dt*v - b - dt*w
			end += z * z
		}
		require(t, float64(result[1]) <= math.Sqrt(start)*(1+4*eps) && float64(result[1]) <= math.Sqrt(end)*(1+4*eps), c.label)
		return result[:], nil
	})
	require(t, r.rows == 24 && r.errorRows == 6, r)
}

func TestLinearClosestApproachFixturePathProperties(t *testing.T) {
	testPathProperties[float64](t)
	testPathProperties[float32](t)
}

func testEncounterGeometry[T Float](t *testing.T) {
	t.Helper()
	r1, v1, r2, v2 := [3]T{0.25, -0.5, 1}, [3]T{0.5, 0.25, -1}, [3]T{3, 2, -1}, [3]T{-1, -0.5, 0.25}
	original, err := LinearClosestApproach(r1, v1, r2, v2, 4)
	require(t, err == nil, err)
	shift := [3]T{1024, 0, 0}
	moved, err := LinearClosestApproach(Add(r1, shift), v1, Add(r2, shift), v2, 4)
	require(t, err == nil && original == moved, moved)
	p := [][3]T{r1, r2, {1, 2, 3}}
	q := make([][3]T, len(p))
	for i, v := range p {
		q[i] = Add(v, shift)
	}
	i, j, d, err := ClosestPair(p)
	require(t, err == nil, err)
	a, b, e, err := ClosestPair(q)
	require(t, err == nil && i == a && j == b && d == e, e)
	near, err := LinearClosestApproach([3]T{}, [3]T{}, [3]T{1, 1e-8, 0}, [3]T{-1, 0, 0}, 2)
	require(t, err == nil && near[0] == 1 && abs(near[1]-T(1e-8)) <= epsilon[T]()*T(1e-8), near)
	for _, positions := range [][][3]T{{{}, {3, 0, 0}, {1, 0, 0}, {5, 0, 0}}, {{}, {2, 0, 0}, {1, 0, 0}, {3, 0, 0}}, {{}, {}, {}}} {
		i, j, d, err := ClosestPair(positions)
		require(t, err == nil && i == 0 && j == choose(len(positions) == 3, 1, 2) && d == choose(len(positions) == 3, T(0), T(1)), positions)
	}
}

func TestClosestPairLinearClosestApproachTranslationNearMissAndTies(t *testing.T) {
	testEncounterGeometry[float64](t)
	testEncounterGeometry[float32](t)
}

func testCollisionMergeProperties[T Float](t *testing.T) {
	t.Helper()
	when, hit, err := LinearCollisionTime([3]T{}, [3]T{}, [3]T{2, 0, 0}, [3]T{-1, 0, 0}, 1, 3)
	require(t, err == nil && hit && when == 1, when)
	m, r, v, err := MergePair(T(2), [3]T{}, [3]T{1, 0, 0}, T(3), [3]T{5, 0, 0}, [3]T{0, 1, 0})
	require(t, err == nil, err)
	ms, rs, vs, err := MergePair(T(3), [3]T{5, 0, 0}, [3]T{0, 1, 0}, T(2), [3]T{}, [3]T{1, 0, 0})
	tol := 4 * epsilon[T]()
	require(t, err == nil && m == ms && Norm(Sub(r, rs)) <= tol && Norm(Sub(v, vs)) <= tol && abs(m*v[0]-2) <= tol && abs(m*v[1]-3) <= tol, v)
	_, _, _, err = MergePair(T(0), [3]T{}, [3]T{}, T(0), [3]T{}, [3]T{})
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestLinearCollisionTimeMergePairProperties(t *testing.T) {
	testCollisionMergeProperties[float64](t)
	testCollisionMergeProperties[float32](t)
}

func testEncounterErrors[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	// Given invalid positions, when checked, then the typed error identifies pos.
	for _, pos := range [][][3]T{nil, {{}}, {{nan, 0, 0}}, {{}, {inf, 0, 0}}} {
		_, _, _, err := ClosestPair(pos)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "pos", err)
	}
	// Multiple invalid arguments prove the first failing input is retained.
	for _, f := range []string{"linear_closest_approach", "linear_collision_time", "merge_pair"} {
		base := []float64{0, 0, 0, 0, 0, 0, 2, 0, 0, -1, 0, 0, 1, 3}
		offsets, names := []int{0, 3, 6, 9, 12}, []string{"r1", "v1", "r2", "v2", "dt"}
		if f == "linear_collision_time" {
			offsets = append(offsets, 13)
			names = []string{"r1", "v1", "r2", "v2", "radius_sum", "dt"}
		}
		if f == "merge_pair" {
			base = []float64{2, 0, 0, 0, 1, 0, 0, 3, 5, 0, 0, 0, 1, 0}
			offsets = []int{0, 1, 4, 7, 8, 11}
			names = []string{"mu1", "r1", "v1", "mu2", "r2", "v2"}
		}
		for i, at := range offsets {
			args := append([]float64(nil), base...)
			for _, later := range offsets[i:] {
				args[later] = math.NaN()
			}
			c := replayCase[T]{function: f, args: args}
			_, err := encounterCase(c)
			require(t, errorMatches("InvalidInput:"+names[i], err), err)
			args[at] = math.Inf(-1)
			_, err = encounterCase(c)
			require(t, errorMatches("InvalidInput:"+names[i], err), err)
		}
	}
	for _, tc := range []struct {
		f    string
		args []float64
		name string
	}{
		{"linear_closest_approach", []float64{0, 0, 0, 0, 0, 0, 2, 0, 0, -1, 0, 0, -1}, "dt"},
		{"linear_collision_time", []float64{0, 0, 0, 0, 0, 0, 2, 0, 0, -1, 0, 0, -1, -1}, "radius_sum"},
		{"linear_collision_time", []float64{0, 0, 0, 0, 0, 0, 2, 0, 0, -1, 0, 0, 1, -1}, "dt"},
		{"merge_pair", []float64{-1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0}, "mu1"},
		{"merge_pair", []float64{1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0}, "mu2"},
	} {
		_, err := encounterCase(replayCase[T]{function: tc.f, args: tc.args})
		require(t, errorMatches("InvalidInput:"+tc.name, err), err)
	}
	huge := T(choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	_, _, _, err := ClosestPair([][3]T{{huge, 0, 0}, {-huge, 0, 0}})
	var noValue *NoValueError
	require(t, errors.As(err, &noValue), err)
	_, err = LinearClosestApproach([3]T{}, [3]T{}, [3]T{huge, 0, 0}, [3]T{}, 1)
	require(t, errors.Is(err, ErrNoValue), err)
	_, _, err = LinearCollisionTime([3]T{}, [3]T{}, [3]T{huge, 0, 0}, [3]T{-1, 0, 0}, 1, 1)
	require(t, errors.Is(err, ErrNoValue), err)
	_, _, _, err = MergePair(huge, [3]T{}, [3]T{}, huge, [3]T{}, [3]T{})
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestClosestPairLinearClosestApproachLinearCollisionTimeMergePairErrors(t *testing.T) {
	testEncounterErrors[float64](t)
	testEncounterErrors[float32](t)
}
