package nbody

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"
)

// dataRows reads a generated table of tests/data; "#" lines are comments.
func dataRows(t *testing.T, name string) (rows [][]float64) {
	t.Helper()
	for _, line := range strings.Split(strings.TrimSpace(string(repoFile(t, "tests/data/"+name))), "\n") {
		if !strings.HasPrefix(line, "#") {
			rows = append(rows, numbers(t, strings.ReplaceAll(line, "\t", ",")))
		}
	}
	return rows
}

// bodiesAt holds the seven columns from at of each row as replay bodies: mu, pos, vel.
func bodiesAt(rows [][]float64, at int) replayCase[float64] {
	c := replayCase[float64]{bodies: make([][7]float64, len(rows))}
	for i, v := range rows {
		copy(c.bodies[i][:], v[at:])
	}
	return c
}

// worstError is the largest error of one body, relative to the size of its reference vector.
func worstError(got, want [][3]float64) (worst float64) {
	for i := range want {
		worst = math.Max(worst, Norm(Sub(got[i], want[i]))/Norm(want[i]))
	}
	return worst
}

func runTree[T Float](mu []T, pos [][3]T, softening, theta T) ([][3]T, error) {
	acc := make([][3]T, len(mu))
	work := TreeWork[T]{make([]TreeNode[T], 512), make([]int, len(mu))}
	return acc, AccelerationsTreeBH86(mu, pos, softening, theta, work, acc)
}

func runTiled[T Float](mu []T, pos [][3]T, softening T, tile int) ([][3]T, error) {
	acc := make([][3]T, len(mu))
	return acc, AccelerationsTiledNHP07(mu, pos, softening, tile, acc)
}

// errOf drops the value of a call, so that a table can hold its error.
func errOf[V any](_ V, err error) error { return err }

// Given the mpmath direct sum of tests/data/tree.tsv, when tree and tiled run, then they agree as in Rust.
func TestTreeAndTiledMatchReference(t *testing.T) {
	c := bodiesAt(dataRows(t, "tree.tsv"), 0)
	mu, pos, want := c.mu(), c.pos(), c.vel() // the reference acceleration is in the vel columns
	for theta, limit := range map[float64]float64{0: 1e-12, 0.3: 1e-2, 0.7: 1e-1, 1e6: math.MaxFloat64} {
		got, err := runTree(mu, pos, 0.05, theta)
		worst := worstError(got, want)
		require(t, err == nil && worst < limit && (theta != 0.7 || worst > 1e-6), theta)
	}
	for _, tile := range []int{1, 5, 7, 16, 48, 1000, math.MaxInt} {
		got, err := runTiled(mu, pos, 0.05, tile)
		require(t, err == nil && worstError(got, want) < 1e-12, tile)
	}
}

// Given bad input or a short work slice, when a kernel runs, then the typed error names it.
func TestTreeAndTiledErrors(t *testing.T) {
	mu, same := []float64{1, 1, 1}, [][3]float64{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
	two, acc := [][3]float32{{}, {1, 0, 0}}, make([][3]float32, 2)
	short := func(nodes, order, n int) error {
		work := TreeWork[float32]{make([]TreeNode[float32], nodes), make([]int, order)}
		return AccelerationsTreeBH86([]float32{1, 1}, two, 0, 0.5, work, acc[:n])
	}
	for err, name := range map[error]string{
		errOf(runTree[float64](nil, nil, 0.1, 0.5)): "mu", errOf(runTiled[float64](nil, nil, 0.1, 2)): "mu",
		errOf(runTree(mu, nil, 0.1, 0.5)): "pos", errOf(runTiled(mu, same, -1, 2)): "softening",
		errOf(runTree(mu, same, -1, 0.5)): "softening", errOf(runTiled(mu, nil, 0.1, 2)): "pos",
		errOf(runTree(mu, same, 0.1, math.NaN())): "theta", errOf(runTiled(mu, same, 0.1, 0)): "tile",
		short(0, 2, 2): "nodes", short(2, 2, 2): "nodes", short(8, 1, 2): "order", short(8, 2, 1): "acc",
		AccelerationsTiledNHP07([]float32{1, 1}, two, 0, 1, acc[:1]): "acc",
	} {
		require(t, errorMatches("InvalidInput:"+name, err), err)
	}
	require(t, errors.Is(errOf(runTree(mu, same, 0, 0.5)), ErrNoValue), "tree")
	require(t, errors.Is(errOf(runTiled(mu, same, 0, 2)), ErrNoValue), "tiled")
	got, err := runTree(mu, same, 0.1, 0.5)
	require(t, err == nil && got[2] == [3]float64{}, err)
	require(t, errOf(runTree(mu, [][3]float64{{}, {1e-30, 0, 0}, {1, 0, 0}}, 0.1, 0)) == nil, "close pair")
}

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(math.Abs(b), 1e-3) }

// Given the mpmath reference of tests/data/units.tsv, when ToHenonHM86 scales the system, then it
// agrees to 1e-12, and ToPhysical returns the center-of-mass start values.
func TestToHenonHM86MatchesReference(t *testing.T) {
	rows := dataRows(t, "units.tsv")
	in, want := bodiesAt(rows[:len(rows)-1], 0), bodiesAt(rows[:len(rows)-1], 7)
	mu, pos, vel := in.mu(), in.pos(), in.vel()
	startPos, startVel := in.pos(), in.vel()
	require(t, ToCenterOfMassFrame(mu, startPos, startVel) == nil, "frame")
	u, err := ToHenonHM86(mu, pos, vel)
	unit := rows[len(rows)-1]
	require(t, err == nil && near(u.Mass, unit[0]) && near(u.Length, unit[1]) && near(u.Time, unit[2]), u)
	require(t, slices.EqualFunc(mu, want.mu(), near), "mu")
	require(t, slices.EqualFunc(flat(pos, vel), flat(want.pos(), want.vel()), near), "state")
	e, err := Energy(mu, pos, vel, 0)
	require(t, err == nil && math.Abs(e+0.25) < 1e-13, e)
	require(t, u.ToPhysical(pos, vel) == nil, "to physical")
	require(t, slices.EqualFunc(flat(pos, vel), flat(startPos, startVel), near), "round trip")
}

func TestHenonUnitsAndErrors(t *testing.T) {
	u, err := HenonUnitsHM86(2.0e30, 1.5e11, 6.6743e-11)
	want := math.Sqrt(1.5e11 * 1.5e11 * 1.5e11 / (6.6743e-11 * 2.0e30))
	require(t, err == nil && math.Abs(u.Time-want) <= 1e-14*want && u.Length == 1.5e11 && u.Mass == 2.0e30, u)
	w, err := HenonUnitsHM86[float32](1, 4, 1)
	require(t, err == nil && w.Time == 8, w)
	require(t, errors.Is(errOf(HenonUnitsHM86(1, 1e300, 1)), ErrNoValue), "time")
	mu, pos, vel := []float64{1, 1}, [][3]float64{{-1, 0, 0}, {1, 0, 0}}, make([][3]float64, 2)
	for err, name := range map[error]string{
		errOf(ToHenonHM86([]float64{0, 0}, pos, vel)):        "mu",
		errOf(ToHenonHM86(nil, pos, vel)):                    "mu",
		errOf(ToHenonHM86([]float64{-1, 2}, pos, vel)):       "mu",
		errOf(ToHenonHM86(mu, pos, vel[:1])):                 "vel",
		UnitSystem[float64]{0, 1, 1}.ToPhysical(pos, vel):    "length",
		UnitSystem[float64]{1, -1, 1}.FromPhysical(pos, vel): "mass",
		errOf(HenonUnitsHM86(0.0, 1, 1)):                     "total_mass",
		errOf(HenonUnitsHM86(1, math.NaN(), 1)):              "virial_radius",
		errOf(HenonUnitsHM86(1, 1, math.Inf(1))):             "g",
	} {
		require(t, errorMatches("InvalidInput:"+name, err), err)
	}
	fast := [][3]float64{{0, 9, 0}, {0, -9, 0}}
	require(t, errors.Is(errOf(ToHenonHM86(mu, pos, fast)), ErrNoValue), "unbound")
	err = UnitSystem[float64]{1e300, 1, 1e-10}.ToPhysical(pos, fast)
	require(t, errors.Is(err, ErrNoValue) && pos[1][0] == 1 && fast[0][1] == 9, err)
}
