package nbody

// Add returns a+b componentwise, retaining their common units.
// Inputs are unchecked; no errors are returned, and nonfinite values propagate.
func Add[T Float](a, b [3]T) [3]T { return [3]T{a[0] + b[0], a[1] + b[1], a[2] + b[2]} }

// Sub returns a-b componentwise, retaining their common units.
// Inputs are unchecked; no errors are returned, and nonfinite values propagate.
func Sub[T Float](a, b [3]T) [3]T { return [3]T{a[0] - b[0], a[1] - b[1], a[2] - b[2]} }

// Scale returns s*a componentwise, with the product of scalar and vector units.
// Inputs are unchecked; no errors are returned, and nonfinite values propagate.
func Scale[T Float](s T, a [3]T) [3]T { return [3]T{s * a[0], s * a[1], s * a[2]} }

// Dot returns (a0*b0+a1*b1)+a2*b2, with the product of the input units.
// Inputs are unchecked; no errors are returned. Products may overflow.
func Dot[T Float](a, b [3]T) T { return T(T(a[0]*b[0])+T(a[1]*b[1])) + T(a[2]*b[2]) }

// Cross returns [a1*b2-a2*b1,a2*b0-a0*b2,a0*b1-a1*b0], with the
// product of the input units. Inputs are unchecked; no errors are returned.
func Cross[T Float](a, b [3]T) [3]T {
	return [3]T{T(a[1]*b[2]) - T(a[2]*b[1]), T(a[2]*b[0]) - T(a[0]*b[2]), T(a[0]*b[1]) - T(a[1]*b[0])}
}

// Norm returns sqrt(Dot(a,a)), in the units of a. Inputs are unchecked;
// no errors are returned. Direct squares may overflow or underflow even when
// the true length is representable; this does not use a scaled hypotenuse.
func Norm[T Float](a [3]T) T { return sqrt(Dot(a, a)) }
