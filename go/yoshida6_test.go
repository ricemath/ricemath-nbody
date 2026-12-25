package nbody

import (
	"strconv"
	"testing"
)

// yoshida6Cases reads the byte copy of tests/fixtures/yoshida6.tsv in testdata/fixtures.
func yoshida6Cases[T Float](t *testing.T) []replayCase[T] {
	t.Helper()
	all := table(t, choose(is32[T](), "yoshida6_f32.tsv", "yoshida6.tsv"), "function case args system index error o scale k x")
	sys := systems(t)
	result := make([]replayCase[T], 0, len(all.Rows))
	for _, r := range all.Rows {
		index, err := strconv.Atoi(r[4])
		require(t, err == nil && index >= 0, r)
		bodies, ok := sys[r[3]]
		require(t, ok || r[3] == "-", r)
		result = append(result, replayCase[T]{r[0], r[1], r[3], r[5], numbers(t, r[2]), bodies, index, number(t, r[6]), number(t, r[7]), number(t, r[8]), number(t, r[9]), r[9] != "-"})
	}
	return result
}

// Given the yoshida6 fixture rows, when replayed, then every row meets its O bound and typed error.
func TestYoshida6Replay(t *testing.T) {
	all := yoshida6Cases[float64](t)
	r, failures := replayRows(all, "yoshida6", func(c replayCase[float64]) ([]float64, error) {
		p, v := c.pos(), c.vel()
		err := Yoshida6(c.mu(), p, v, c.work(), c.arg(0), c.arg(1), c.steps(2))
		return flat(p, v), err
	})
	require(t, failures == "", failures)
	require(t, r.rows == len(all) && r.rows > 0, r)
	t.Logf("yoshida6: %+v", r)
}
