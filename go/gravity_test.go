package nbody

import (
	"errors"
	"math"
	"testing"
)

func gravityCase[T Float](c replayCase[T]) ([]T, error) {
	if c.function == "energy" {
		e, err := Energy(c.mu(), c.pos(), c.vel(), c.arg(0))
		return []T{e}, err
	}
	a := c.work()
	err := Accelerations(c.mu(), c.pos(), c.arg(0), a)
	out := make([]T, 0, 3*len(a))
	for _, v := range a {
		out = append(out, v[:]...)
	}
	return out, err
}

// Given the generated cases, when replayed, then O/X bounds and typed errors hold.
func testGravityReplay[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name         string
		rows, errors int
	}{{"accelerations", 99, 9}, {"energy", 22, 10}} {
		r := replay(t, c.name, gravityCase[T])
		require(t, r.rows == c.rows && r.errorRows == c.errors && r.xRows > 0, r)
	}
}

func TestAccelerationsEnergyReplay(t *testing.T) {
	t.Run("float64", testGravityReplay[float64])
	t.Run("float32", testGravityReplay[float32])
}

func gravitySystem[T Float]() ([]T, [][3]T) {
	return []T{3, 4, 5}, [][3]T{{1, 3, 0.5}, {-2, -1, 0}, {1, -1, -0.25}}
}

func TestAccelerationsThirdLawTranslationAndMassScaling(t *testing.T) {
	mu, p := gravitySystem[float64]()
	a, b, c := make([][3]float64, 3), make([][3]float64, 3), make([][3]float64, 3)
	require(t, Accelerations(mu, p, 0, a) == nil, "force")
	for j := range 3 {
		sum, size := 0.0, 0.0
		for i, m := range mu {
			sum += m * a[i][j]
			size += math.Abs(m * a[i][j])
		}
		require(t, math.Abs(sum) <= 8*epsilon[float64]()*size, sum)
	}
	require(t, Accelerations(mu, p, 0.1, a) == nil, "force")
	q := make([][3]float64, 3)
	for i := range p {
		for j := range 3 {
			q[i][j] = p[i][j] + 64
		}
	}
	require(t, Accelerations(mu, q, 0.1, b) == nil, "translated force")
	for i := range mu {
		mu[i] *= 4
	}
	require(t, Accelerations(mu, p, 0.1, c) == nil, "scaled force")
	for i := range a {
		for j := range 3 {
			require(t, math.Float64bits(a[i][j]) == math.Float64bits(b[i][j]), "translation bits")
			require(t, math.Float64bits(4*a[i][j]) == math.Float64bits(c[i][j]), "mass scaling bits")
		}
	}
}

func TestAccelerationsEnergySofteningCircularAndFloat32(t *testing.T) {
	mu := []float64{1, 1}
	p := [][3]float64{{}, {1e-3, 0, 0}}
	hard, soft := make([][3]float64, 2), make([][3]float64, 2)
	require(t, Accelerations(mu, p, 0, hard) == nil, "hard force")
	require(t, Accelerations(mu, p, 1e-2, soft) == nil, "soft force")
	require(t, soft[0][0] > 0 && soft[0][0] < 0.01*hard[0][0], soft)
	e, err := Energy(mu, [][3]float64{{-1, 0, 0}, {1, 0, 0}}, [][3]float64{{0, -0.5, 0}, {0, 0.5, 0}}, 0)
	require(t, err == nil && math.Abs(e+0.25) <= 4*epsilon[float64](), e)
	m32, p32 := gravitySystem[float32]()
	m64, p64 := gravitySystem[float64]()
	a32, a64 := make([][3]float32, 3), make([][3]float64, 3)
	require(t, Accelerations(m32, p32, 0, a32) == nil, "float32 force")
	require(t, Accelerations(m64, p64, 0, a64) == nil, "float64 force")
	for i := range a32 {
		for j := range 3 {
			require(t, math.Abs(float64(a32[i][j])-a64[i][j]) <= 64*float64(epsilon[float32]())*5, a32)
		}
	}
}

// Given invalid arguments, when evaluated, then errors.As identifies the first bad input.
func TestAccelerationsEnergyThirdLawAndErrors(t *testing.T) {
	mu, p := []float64{2, 3}, [][3]float64{{}, {0, 2, 0}}
	a := make([][3]float64, 2)
	require(t, Accelerations(mu, p, 0, a) == nil && a[0] == [3]float64{0, 0.75, 0} && a[1] == [3]float64{0, -0.5, 0}, a)
	for _, c := range []struct {
		mu   []float64
		p    [][3]float64
		n    int
		soft float64
		name string
	}{
		{nil, nil, 0, -1, "mu"},
		{[]float64{-1}, nil, 0, -1, "mu"},
		{[]float64{math.NaN()}, nil, 0, 0, "mu"},
		{mu, nil, 1, -1, "pos"},
		{mu, [][3]float64{{math.Inf(1), 0, 0}, {}}, 1, -1, "pos"},
		{mu, p, 1, -1, "acc"},
		{mu, p, 2, -1, "softening"},
		{mu, p, 2, math.NaN(), "softening"},
	} {
		var invalid *InvalidInputError
		out := make([][3]float64, c.n)
		err := Accelerations(c.mu, c.p, c.soft, out)
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, err)
	}
	err := Accelerations(mu, make([][3]float64, 2), 0, a)
	var noValue *NoValueError
	require(t, errors.As(err, &noValue), err)
	for _, c := range []struct {
		v    [][3]float64
		soft float64
		name string
	}{{nil, 0, "vel"}, {make([][3]float64, 2), -1, "softening"}} {
		_, err := Energy(mu, p, c.v, c.soft)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, err)
	}
}
