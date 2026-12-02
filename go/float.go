package nbody

import "math"

// abs and copysign are exact bit operations; round and sqrt give the correctly
// rounded results also for float32. The other math wrappers use Go algorithms,
// rather than Rust libm, and evaluate float32 inputs in float64 before rounding
// to T. Agreement with Rust is measured by the unchanged fixture tolerances,
// not a promise of identical transcendental bits.
func is32[T Float]() bool { return T(1+0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func copysign[T Float](x, y T) T { return T(math.Copysign(float64(x), float64(y))) }
func round[T Float](x T) T       { return T(math.Round(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T        { return T(math.Cbrt(float64(x))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // Keep the Rust Float method name for this wrapper.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Keep the Rust Float method name for this wrapper.
func ln_1p[T Float](x T) T    { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T      { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T     { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T     { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T     { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T { return T(math.Atan2(float64(x), float64(y))) }
func sinh[T Float](x T) T     { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T     { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T     { return T(math.Tanh(float64(x))) }
func asinh[T Float](x T) T    { return T(math.Asinh(float64(x))) }
func atanh[T Float](x T) T    { return T(math.Atanh(float64(x))) }
func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{name, "must be finite"}
	}
	return nil
}

func checkMu[T Float](mu []T) error {
	if len(mu) == 0 {
		return &InvalidInputError{"mu", "must hold at least one body"}
	}
	for _, m := range mu {
		if !isFinite(m) || m < 0 {
			return &InvalidInputError{"mu", "each value must be finite and at least 0"}
		}
	}
	return nil
}

func checkVectors[T Float](name string, v [][3]T, n int) error {
	if err := checkLen(name, len(v), n); err != nil {
		return err
	}
	for _, a := range v {
		for _, x := range a {
			if !isFinite(x) {
				return &InvalidInputError{name, "each part must be finite"}
			}
		}
	}
	return nil
}

func checkLen(name string, length, n int) error {
	if length != n {
		return &InvalidInputError{name, "must have one entry for each body"}
	}
	return nil
}

func checkSoftening[T Float](v T) error {
	if err := checkFinite("softening", v); err != nil {
		return err
	}
	if v < 0 {
		return &InvalidInputError{"softening", "must be at least 0"}
	}
	return nil
}
