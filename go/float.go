//nolint:unused // Shared float helpers also serve the later Go API ports.
package nbody

import (
	"math"
	"slices"
)

// abs/copysign are exact; round/sqrt are correctly rounded, including float32.
// Other wrappers use Go algorithms rather than libm, rounding float64 results
// to T for float32. Agreement is governed by the unchanged fixture tolerances.
func is32[T Float]() bool { return T(1+0x1p-24) == T(1) }

func choose[T any](condition bool, yes, no T) T {
	if condition {
		return yes
	}
	return no
}
func epsilon[T Float]() T          { return choose(is32[T](), T(0x1p-23), T(0x1p-52)) }
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T       { return choose(x < y, x, y) }
func fmax[T Float](x, y T) T       { return choose(x > y, x, y) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func copysign[T Float](x, y T) T   { return T(math.Copysign(float64(x), float64(y))) }
func round[T Float](x T) T         { return T(math.Round(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T         { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T          { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T           { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T          { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T          { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T          { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T      { return T(math.Atan2(float64(x), float64(y))) }
func sinh[T Float](x T) T          { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T          { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T          { return T(math.Tanh(float64(x))) }
func asinh[T Float](x T) T         { return T(math.Asinh(float64(x))) }
func atanh[T Float](x T) T         { return T(math.Atanh(float64(x))) }
func inputError(name, reason string, bad bool) error {
	if bad {
		return &InvalidInputError{name, reason}
	}
	return nil
}

func checkFinite[T Float](name string, v T) error {
	return inputError(name, "must be finite", !isFinite(v))
}

func checkMu[T Float](mu []T) error {
	if len(mu) == 0 {
		return &InvalidInputError{"mu", "must hold at least one body"}
	}
	return inputError("mu", "each value must be finite and at least 0", slices.ContainsFunc(mu, func(m T) bool { return !isFinite(m) || m < 0 }))
}

func checkVectors[T Float](name string, v [][3]T, n int) error {
	if err := checkLen(name, len(v), n); err != nil {
		return err
	}
	return inputError(name, "each part must be finite", slices.ContainsFunc(v, func(a [3]T) bool { return !isFinite(a[0]) || !isFinite(a[1]) || !isFinite(a[2]) }))
}

func checkLen(name string, length, n int) error {
	return inputError(name, "must have one entry for each body", length != n)
}

func checkSoftening[T Float](v T) error {
	if err := checkFinite("softening", v); err != nil {
		return err
	}
	return inputError("softening", "must be at least 0", v < 0)
}
