package nbody

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-nbody-rust/go/internal/fixture"
)

type (
	report struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replayCase[T Float] struct {
		function, label, system, want string
		args                          []float64
		bodies                        [][7]float64
		index                         int
		oracle, scale, k, x           float64
		hasX                          bool
	}
)

func number(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	if !ok {
		return math.NaN()
	}
	return v
}

func numbers(t *testing.T, s string) []float64 {
	t.Helper()
	v, err := fixture.Floats(s, ",")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func table(t *testing.T, name, columns string) *fixture.Table {
	t.Helper()
	v, err := fixture.Read(filepath.Join("../tests/fixtures", name))
	if err != nil {
		t.Fatal(err)
	}
	if strings.Join(v.Columns, " ") != columns {
		t.Fatalf("%s: columns %v", name, v.Columns)
	}
	return v
}

func systems(t *testing.T) map[string][][7]float64 {
	t.Helper()
	result := make(map[string][][7]float64)
	for _, row := range table(t, "systems.tsv", "system n values").Rows {
		values := numbers(t, row[2])
		n, err := strconv.Atoi(row[1])
		if err != nil || len(values) != 7*n {
			t.Fatalf("bad system %s", row[0])
		}
		bodies := make([][7]float64, n)
		for i := range bodies {
			copy(bodies[i][:], values[7*i:7*i+7])
		}
		result[row[0]] = bodies
	}
	return result
}

func cases[T Float](t *testing.T) []replayCase[T] {
	t.Helper()
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	all := table(t, name, "function case args system index error o scale k x")
	sys := systems(t)
	result := make([]replayCase[T], 0, len(all.Rows))
	for _, r := range all.Rows {
		index, err := strconv.Atoi(r[4])
		if err != nil || index < 0 {
			t.Fatalf("bad index %s", r[4])
		}
		bodies, ok := sys[r[3]]
		if !ok && r[3] != "-" {
			t.Fatalf("no system %s", r[3])
		}
		c := replayCase[T]{r[0], r[1], r[3], r[5], numbers(t, r[2]), bodies, index, number(t, r[6]), number(t, r[7]), number(t, r[8]), number(t, r[9]), r[9] != "-"}
		_ = flat(c.pos(), c.vel())
		_ = c.mu()
		_ = c.work()
		_ = c.vec3(0)
		_ = c.steps(0)
		result = append(result, c)
	}
	return result
}

func (c replayCase[T]) mu() []T {
	out := make([]T, len(c.bodies))
	for i, b := range c.bodies {
		out[i] = fromF64[T](b[0])
	}
	return out
}

func (c replayCase[T]) vectors(at int, short string) [][3]T {
	n := len(c.bodies)
	if c.label == short && n > 0 {
		n--
	}
	out := make([][3]T, n)
	for i := range out {
		for j := range out[i] {
			out[i][j] = fromF64[T](c.bodies[i][at+j])
		}
	}
	return out
}
func (c replayCase[T]) pos() [][3]T { return c.vectors(1, "short_pos") }
func (c replayCase[T]) vel() [][3]T { return c.vectors(4, "short_vel") }
func (c replayCase[T]) work() [][3]T {
	n := len(c.bodies)
	if (c.label == "short_acc" || c.label == "short_out") && n > 0 {
		n--
	}
	return make([][3]T, n)
}

func (c replayCase[T]) arg(i int) T {
	if i < 0 || i >= len(c.args) {
		return fromF64[T](math.NaN())
	}
	return fromF64[T](c.args[i])
}
func (c replayCase[T]) vec3(i int) [3]T { return [3]T{c.arg(i), c.arg(i + 1), c.arg(i + 2)} }
func (c replayCase[T]) steps(i int) uint32 {
	if i < 0 || i >= len(c.args) {
		return 0
	}
	v, err := strconv.ParseUint(strconv.FormatFloat(c.args[i], 'f', -1, 64), 10, 32)
	if err != nil {
		return 0
	}
	return uint32(v)
}

func flat[T Float](pos, vel [][3]T) []T {
	out := make([]T, 0, 6*len(pos))
	for i, p := range pos {
		if i >= len(vel) {
			break
		}
		out = append(out, p[:]...)
		out = append(out, vel[i][:]...)
	}
	return out
}

func errorMatches(want string, got error) bool {
	var e *InvalidInputError
	return (strings.HasPrefix(want, "InvalidInput:") && errors.As(got, &e) && e.Name == strings.TrimPrefix(want, "InvalidInput:")) || (want == "NoValue" && errors.Is(got, ErrNoValue))
}

// checkValue preserves both bounds: O uses k*eps*scale; X adds abs(x-o).
// Zero scale is exact. Worst is measured in eps*scale, not in the bound.
func checkValue[T Float](c replayCase[T], values []T, r *report) []string {
	if c.index >= len(values) {
		return []string{"missing component"}
	}
	y := float64(values[c.index])
	unit := float64(epsilon[T]()) * c.scale
	bound := c.k * unit
	delta := math.Abs(y - c.oracle)
	if unit > 0 {
		r.worst = math.Max(r.worst, delta/unit)
	}
	var failures []string
	if math.IsNaN(delta) || delta > bound {
		failures = append(failures, fmt.Sprintf("route O: got %g oracle %g error %g bound %g", y, c.oracle, delta, bound))
	}
	if c.hasX {
		r.xRows++
		dx := math.Abs(y - c.x)
		if math.IsNaN(dx) || dx > bound+math.Abs(c.x-c.oracle) {
			failures = append(failures, fmt.Sprintf("route X: got %g x %g", y, c.x))
		}
	}
	return failures
}

// replayRows computes each consecutive case once and collects all failures.
// Callbacks accommodate every argument shape via the typed case accessors.
func replayRows[T Float](all []replayCase[T], function string, f func(replayCase[T]) ([]T, error)) (report, string) {
	var r report
	var failures []string
	var values []T
	var err error
	last := ""
	have := false
	for _, c := range all {
		if c.function != function {
			continue
		}
		r.rows++
		if !have || c.label != last {
			values, err = f(c)
			last = c.label
			have = true
		}
		var bad []string
		switch {
		case c.want != "-":
			r.errorRows++
			if !errorMatches(c.want, err) {
				bad = []string{fmt.Sprintf("expected %s got %v", c.want, err)}
			}
		case err != nil:
			bad = []string{err.Error()}
		default:
			bad = checkValue(c, values, &r)
		}
		for _, failure := range bad {
			failures = append(failures, fmt.Sprintf("%s %s system=%s index=%d: %s", function, c.label, c.system, c.index, failure))
		}
	}
	if r.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		return r, "failed rows:\n" + strings.Join(failures, "\n")
	}
	return r, ""
}

func replay[T Float](t *testing.T, function string, f func(replayCase[T]) ([]T, error)) report {
	t.Helper()
	r, failures := replayRows(cases[T](t), function, f)
	if failures != "" {
		t.Errorf("%s", failures)
	}
	t.Logf("%s: %+v", function, r)
	return r
}
