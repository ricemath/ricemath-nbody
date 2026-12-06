//go:build cgo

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
