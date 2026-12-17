package nbody

import (
	"errors"
	"math"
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

func inputName(err error) string {
	var e *InvalidInputError
	if errors.As(err, &e) {
		return e.Name
	}
	return ""
}

// Given the mpmath direct sum of tests/data/tree.tsv, when tree and tiled run, then they agree as in Rust.
func TestTreeAndTiledMatchReference(t *testing.T) {
	rows := dataRows(t, "tree.tsv")
	mu, pos, want := make([]float64, 0, len(rows)), make([][3]float64, 0, len(rows)), make([][3]float64, 0, len(rows))
	for _, v := range rows {
		mu, pos, want = append(mu, v[0]), append(pos, [3]float64(v[1:4])), append(want, [3]float64(v[4:7]))
	}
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

func TestTreeAndTiledErrors(t *testing.T) {
	mu, same := []float64{1, 1, 1}, [][3]float64{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
	for _, run := range []func([]float64, [][3]float64, float64) ([][3]float64, error){
		func(m []float64, p [][3]float64, eps float64) ([][3]float64, error) { return runTree(m, p, eps, 0.5) },
		func(m []float64, p [][3]float64, eps float64) ([][3]float64, error) { return runTiled(m, p, eps, 2) },
	} {
		_, err := run(nil, nil, 0.1)
		require(t, inputName(err) == "mu", err)
		_, err = run(mu, nil, 0.1)
		require(t, inputName(err) == "pos", err)
		_, err = run(mu, same, -1)
		require(t, inputName(err) == "softening", err)
		got, err := run(mu, same, 0.1)
		require(t, err == nil && got[2] == [3]float64{}, err)
		_, err = run(mu, same, 0)
		require(t, errors.Is(err, ErrNoValue), err)
	}
	_, err := runTree(mu, [][3]float64{{}, {1e-30, 0, 0}, {1, 0, 0}}, 0.1, 0)
	require(t, err == nil, err)
	_, err = runTree(mu, same, 0.1, math.NaN())
	require(t, inputName(err) == "theta", err)
	_, err = runTiled(mu, same, 0.1, 0)
	require(t, inputName(err) == "tile", err)
}

// Given a short work slice, when the float32 kernels run, then the error names it.
func TestTreeAndTiledShortSlices(t *testing.T) {
	mu, pos := []float32{1, 1}, [][3]float32{{}, {1, 0, 0}}
	for _, c := range []struct {
		nodes, order, acc int
		want              string
	}{{0, 2, 2, "nodes"}, {2, 2, 2, "nodes"}, {8, 1, 2, "order"}, {8, 2, 1, "acc"}} {
		work := TreeWork[float32]{make([]TreeNode[float32], c.nodes), make([]int, c.order)}
		err := AccelerationsTreeBH86(mu, pos, 0, 0.5, work, make([][3]float32, c.acc))
		require(t, inputName(err) == c.want, err)
	}
	got, err := runTree(mu, pos, 0, 0.5)
	require(t, err == nil && got[0] == [3]float32{1, 0, 0}, got)
	err = AccelerationsTiledNHP07(mu, pos, 0, 1, make([][3]float32, 1))
	require(t, inputName(err) == "acc", err)
}
