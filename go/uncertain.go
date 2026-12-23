package nbody

import (
	"fmt"
	"math"
)

// Measured is a measured number: a value and its standard deviation (same unit as the value).
// A StdDev of 0 is an exact input.
type Measured[T Float] struct{ Value, StdDev T }

// Exact returns a Measured with standard deviation 0.
func Exact[T Float](v T) Measured[T] { return Measured[T]{Value: v} }

// Uncertain is a result with its standard deviation. Value has the bits of the plain result.
// Warning is empty or "near_limit: <input>". An unavailable output has NaN in Value and StdDev,
// and the reason in Err.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       string
	Err           error
}

// String shows the value, the standard deviation and the warning.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != "" {
		s += " (warning: " + u.Warning + ")"
	}
	return s
}

// Propagated is the result of a Propagate form with one output: the output and the full
// partial derivatives, one for each input (also of an exact input).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

func warnNear(input string) string { return "near_limit: " + input }

func checkSDs[T Float](sds []T, names []string) ([]float64, error) {
	if len(sds) != len(names) {
		return nil, &InvalidInputError{"std_devs", "must have one entry for each input"}
	}
	out := make([]float64, len(sds))
	for i, s := range sds {
		if !isFinite(s) || s < 0 {
			return nil, &BadStdDevError{names[i]}
		}
		out[i] = float64(s)
	}
	return out, nil
}

func checkSDsMeasured[T Float](all []Measured[T], names []string) ([]float64, error) {
	sds := make([]T, len(all))
	for i, m := range all {
		sds[i] = m.StdDev
	}
	return checkSDs(sds, names)
}

// checkCorr checks a correlation matrix (symmetric, unit diagonal, positive semidefinite).
func checkCorr[T Float](c [][]T, n int) ([][]float64, error) {
	if c == nil {
		return nil, nil
	}
	bad := func(reason string) ([][]float64, error) { return nil, &BadCorrelationError{reason} }
	if len(c) != n {
		return bad("must have one row for each input")
	}
	const tol = 1e-12
	a := make([][]float64, n)
	for i := range c {
		if len(c[i]) != n {
			return bad("must be square")
		}
		a[i] = make([]float64, n)
		for j, v := range c[i] {
			if !isFinite(v) {
				return bad("is not finite")
			}
			a[i][j] = float64(v)
		}
	}
	for i := range a {
		if math.Abs(a[i][i]-1) > tol {
			return bad("must have 1 on the diagonal")
		}
		for j := range i {
			if math.Abs(a[i][j]-a[j][i]) > tol {
				return bad("is not symmetric")
			}
		}
	}
	if !positiveSemidefinite(a, tol) {
		return bad("is not positive semidefinite")
	}
	return a, nil
}

// positiveSemidefinite uses a Cholesky factor with tolerance: a zero pivot needs a zero rest of its column.
func positiveSemidefinite(a [][]float64, tol float64) bool {
	n := len(a)
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := range n {
		d := a[j][j]
		for k := range j {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return false
		}
		root := 0.0
		if d > tol {
			root = math.Sqrt(d)
			l[j][j] = root
		}
		for i := j + 1; i < n; i++ {
			s := a[i][j]
			for k := range j {
				s -= l[i][k] * l[j][k]
			}
			if root == 0 {
				if math.Abs(s) > 1e-9 {
					return false
				}
				continue
			}
			l[i][j] = s / root
		}
	}
	return true
}

// stdDevOf returns sqrt(sum g_i g_j u_i u_j r_ij); exact inputs add nothing.
func stdDevOf(g, u []float64, r [][]float64) float64 {
	variance := 0.0
	for i := range g {
		if u[i] == 0 {
			continue
		}
		for j := range g {
			if u[j] == 0 {
				continue
			}
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			variance += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	if variance > 0 {
		return math.Sqrt(variance)
	}
	return 0
}

// finish ends a one-output call. strict is the Propagate rule: an exact input counts too.
func finish[T Float](value T, g, u []float64, r [][]float64, warning string, strict bool, reasons []string) (Propagated[T], error) {
	for i := range g {
		if !math.IsInf(g[i], 0) && !math.IsNaN(g[i]) {
			continue
		}
		if strict || u[i] > 0 {
			return Propagated[T]{}, &UnavailableError{reasons[i]}
		}
	}
	sd := stdDevOf(g, u, r)
	if math.IsInf(sd, 0) || math.IsNaN(sd) {
		return Propagated[T]{}, &UnavailableError{"the std_dev is not finite"}
	}
	grad := make([]T, len(g))
	for i, v := range g {
		if !math.IsInf(v, 0) && !math.IsNaN(v) {
			grad[i] = T(v)
		}
	}
	return Propagated[T]{Output: Uncertain[T]{Value: value, StdDev: T(sd), Warning: warning}, Gradient: grad}, nil
}

// nearLow reports whether v - 2 sd leaves a lower bound (strict: the bound itself is outside).
func nearLow(v, sd, bound float64, strict bool) bool {
	low := v - 2*sd
	return low < bound || (strict && low == bound)
}

// nearHigh reports whether v + 2 sd reaches an upper bound that is not in the range.
func nearHigh(v, sd, bound float64) bool { return v+2*sd >= bound }

func splitMeasured[T Float](all []Measured[T], names []string) (values []T, u []float64, err error) {
	u, err = checkSDsMeasured(all, names)
	if err != nil {
		return nil, nil, err
	}
	values = make([]T, len(all))
	for i, m := range all {
		values[i] = m.Value
	}
	return values, u, nil
}

func f64s[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

func lenError(n, values, sds int) error {
	return inputError("values", "must have one entry for each input", values != n || sds != n)
}
