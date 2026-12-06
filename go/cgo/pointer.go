//go:build cgo

package nbodycgo

import "unsafe"

// spare gives C a valid, aligned address for an empty slice (C rejects null).
var spare [4]float64

// base returns the address of the first element, or a valid address if s is empty.
func base[E any](s []E) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(&spare[0]) // C boundary: the C library rejects null pointers
	}
	return unsafe.Pointer(&s[0]) // C boundary: pass the first element of a Go slice
}
