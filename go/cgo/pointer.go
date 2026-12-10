//go:build cgo && ricemath_capi

package nbodycgo

// spare64 and spare32 give C a valid, aligned address for an empty slice (C rejects null).
var (
	spare64 [4]float64
	spare32 [4]float32
)

// base64 returns the address of the first element, or a valid address if s is empty.
// The caller converts the result to *C.double: that needs no unsafe package.
func base64(s []float64) *float64 {
	if len(s) == 0 {
		return &spare64[0]
	}
	return &s[0]
}

// base32 is base64 for float32 slices.
func base32(s []float32) *float32 {
	if len(s) == 0 {
		return &spare32[0]
	}
	return &s[0]
}

// base64v is base64 for slices of 3-vectors: the first component of the first vector.
// A *[3]float64 converts to *[3]C.double, so the caller needs no unsafe package.
func base64v(s [][3]float64) *[3]float64 {
	if len(s) == 0 {
		return (*[3]float64)(spare64[:3])
	}
	return &s[0]
}

// base32v is base64v for float32 slices.
func base32v(s [][3]float32) *[3]float32 {
	if len(s) == 0 {
		return (*[3]float32)(spare32[:3])
	}
	return &s[0]
}
