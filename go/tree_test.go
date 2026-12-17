package nbody

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// dataRows reads a generated table of tests/data without a header line.
func dataRows(t *testing.T, name string) [][]float64 {
	t.Helper()
	var rows [][]float64
	for _, line := range strings.Split(strings.TrimSpace(string(repoFile(t, "tests/data/"+name))), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		row := numbers(t, strings.ReplaceAll(line, "\t", ","))
		rows = append(rows, row)
	}
	return rows
}

func treeSystem(t *testing.T) (mu []float64, pos, want [][3]float64) {
	t.Helper()
	for _, v := range dataRows(t, "tree.tsv") {
		require(t, len(v) == 7, v)
		mu = append(mu, v[0])
		pos = append(pos, [3]float64{v[1], v[2], v[3]})
		want = append(want, [3]float64{v[4], v[5], v[6]})
	}
	return mu, pos, want
}

// worstError is the largest error of one body, relative to the size of its reference vector.
func worstError(got, want [][3]float64) float64 {
	worst := 0.0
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

// Given the mpmath direct sum of tests/data/tree.tsv, when the tree runs, then it agrees as in Rust.
func TestAccelerationsTreeBH86MatchesReference(t *testing.T) {
	mu, pos, want := treeSystem(t)
	worst := func(theta float64) float64 {
		got, err := runTree(mu, pos, 0.05, theta)
		require(t, err == nil, err)
		return worstError(got, want)
	}
	require(t, worst(0) < 1e-12, worst(0))
	require(t, worst(0.3) < 1e-2, worst(0.3))
	require(t, worst(0.7) < 1e-1 && worst(0.7) > 1e-6, worst(0.7))
	require(t, !math.IsInf(worst(1e6), 0) && !math.IsNaN(worst(1e6)), "wide angle")
}

// Given the same reference, when the tiled sum runs with any tile, then it agrees to 1e-12.
func TestAccelerationsTiledNHP07MatchesReference(t *testing.T) {
	mu, pos, want := treeSystem(t)
	for _, tile := range []int{1, 5, 7, 16, 48, 1000, math.MaxInt} {
		got, err := runTiled(mu, pos, 0.05, tile)
		require(t, err == nil && worstError(got, want) < 1e-12, tile)
	}
}

func TestAccelerationsTreeBH86Edges(t *testing.T) {
	_, err := runTree[float64](nil, nil, 0.1, 0.5)
	require(t, inputName(err) == "mu", err)
	one := [][3]float64{{1, 1, 1}}
	got, err := runTree([]float64{1}, one, 0, 0.5)
	require(t, err == nil && got[0] == [3]float64{}, err)
	mu, same := []float64{1, 1, 1}, [][3]float64{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
	got, err = runTree(mu, same, 0.1, 0.5)
	require(t, err == nil && got[2] == [3]float64{}, err)
	_, err = runTree(mu, same, 0, 0.5)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = runTree(mu, [][3]float64{{}, {1e-30, 0, 0}, {1, 0, 0}}, 0.1, 0)
	require(t, err == nil, err)
	_, err = runTree([]float64{1}, nil, 0.1, 0.5)
	require(t, inputName(err) == "pos", err)
	_, err = runTree([]float64{1}, one, -1, 0.5)
	require(t, inputName(err) == "softening", err)
	_, err = runTree([]float64{1}, one, 0.1, math.NaN())
	require(t, inputName(err) == "theta", err)
}

// Given a short work slice, when the float32 tree runs, then the error names it.
func TestAccelerationsTreeBH86WorkSlices(t *testing.T) {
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
}

func TestAccelerationsTiledNHP07Edges(t *testing.T) {
	_, err := runTiled[float64](nil, nil, 0.1, 4)
	require(t, inputName(err) == "mu", err)
	mu, same := []float64{1, 1, 1}, [][3]float64{{1, 1, 1}, {1, 1, 1}, {1, 1, 1}}
	got, err := runTiled(mu, same, 0.1, 2)
	require(t, err == nil && got[1] == [3]float64{}, err)
	_, err = runTiled(mu, same, 0, 2)
	require(t, errors.Is(err, ErrNoValue), err)
	one := [][3]float64{{}}
	_, err = runTiled([]float64{1}, one, 0.1, 0)
	require(t, inputName(err) == "tile", err)
	_, err = runTiled([]float64{1}, nil, 0.1, 1)
	require(t, inputName(err) == "pos", err)
	_, err = runTiled([]float64{1}, one, -1, 1)
	require(t, inputName(err) == "softening", err)
	err = AccelerationsTiledNHP07([]float32{1, 1}, [][3]float32{{}, {1, 0, 0}}, 0, 1, make([][3]float32, 1))
	require(t, inputName(err) == "acc", err)
}
