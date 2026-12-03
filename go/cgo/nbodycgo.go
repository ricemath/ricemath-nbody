//go:build cgo

package nbodycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_nbody_capi.a -ldl -lpthread -lm
#include "ricemath_nbody.h"

#define ARGS(T) const T *mu, size_t mu_len, T *pos, size_t pos_len, T *vel, size_t vel_len, T *acc, size_t acc_len, T s, T dt, uint32_t n, rm_nbody_error_detail *d
static int32_t integ64(int w, ARGS(double)) {
	switch (w) {
	case 0: return rm_nbody_leapfrog_kdk(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	case 1: return rm_nbody_leapfrog_dkd(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	case 2: return rm_nbody_yoshida4(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	case 3: return rm_nbody_triple_jump6(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	default: return rm_nbody_triple_jump8(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	}
}
static int32_t integ32(int w, ARGS(float)) {
	switch (w) {
	case 0: return rm_nbody_leapfrog_kdk_f32(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	case 1: return rm_nbody_leapfrog_dkd_f32(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	case 2: return rm_nbody_yoshida4_f32(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	case 3: return rm_nbody_triple_jump6_f32(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	default: return rm_nbody_triple_jump8_f32(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d);
	}
}
*/
import "C"

import (
	"fmt"
	"strings"
	"unsafe"

	nbody "github.com/ricemath/ricemath-nbody-rust/go"
)

type detail = C.rm_nbody_error_detail

// spare gives C a valid, aligned address for an empty slice (C rejects null).
var spare [4]float64

// base returns the address of the first element, or a valid address if s is empty.
func base[E any](s []E) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(&spare[0]) //nolint:gosec // C boundary: the C library rejects null pointers
	}
	return unsafe.Pointer(&s[0]) //nolint:gosec // C boundary: pass the first element of a Go slice
}

func pd[E any](s []E) *C.double { return (*C.double)(base(s)) }
func pf[E any](s []E) *C.float  { return (*C.float)(base(s)) }
func n[E any](s []E) C.size_t   { return C.size_t(len(s)) }

// call runs f with its own error record and maps the status to an error.
// params lists the C parameter names before detail, in order.
func call(params string, f func(d *detail) C.int32_t) error {
	var d detail
	code := f(&d)
	if code == C.RM_NBODY_OK {
		return nil
	}
	reason := C.GoString(&d.reason[0])
	switch C.rm_nbody_error_kind(code) {
	case C.RM_NBODY_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if names, at := strings.Fields(params), int(code>>8)-1; at >= 0 && at < len(names) {
			name = strings.TrimSuffix(names[at], "_len")
		}
		return &nbody.InvalidInputError{Name: name, Reason: reason}
	case C.RM_NBODY_NO_VALUE:
		return &nbody.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("nbodycgo: %s (code %d): %s", C.GoString(C.rm_nbody_error_kind_name(code)), int(code), reason)
	}
}

const (
	pBodies = "mu mu_len pos pos_len vel vel_len"
	pInteg  = "mu mu_len pos pos_len vel vel_len acc acc_len softening dt steps"
	pJacobi = "mu mu_len pos pos_len vel vel_len out_pos out_pos_len out_vel out_vel_len"
)

func integrate64(w C.int, mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.integ64(w, pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), pd(acc), n(acc), C.double(softening), C.double(dt), C.uint32_t(steps), d)
	})
}

func integrate32(w C.int, mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.integ32(w, pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), pf(acc), n(acc), C.float(softening), C.float(dt), C.uint32_t(steps), d)
	})
}

// LeapfrogKdk advances the system with the Rust leapfrog_kdk.
func LeapfrogKdk(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return integrate64(0, mu, pos, vel, acc, softening, dt, steps)
}

// LeapfrogDkd advances the system with the Rust leapfrog_dkd.
func LeapfrogDkd(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return integrate64(1, mu, pos, vel, acc, softening, dt, steps)
}

// Yoshida4 advances the system with the Rust yoshida4.
func Yoshida4(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return integrate64(2, mu, pos, vel, acc, softening, dt, steps)
}

// TripleJump6 advances the system with the Rust triple_jump6.
func TripleJump6(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return integrate64(3, mu, pos, vel, acc, softening, dt, steps)
}

// TripleJump8 advances the system with the Rust triple_jump8.
func TripleJump8(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return integrate64(4, mu, pos, vel, acc, softening, dt, steps)
}

// LeapfrogKdkF32 is the float32 form of LeapfrogKdk.
func LeapfrogKdkF32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return integrate32(0, mu, pos, vel, acc, softening, dt, steps)
}

// LeapfrogDkdF32 is the float32 form of LeapfrogDkd.
func LeapfrogDkdF32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return integrate32(1, mu, pos, vel, acc, softening, dt, steps)
}

// Yoshida4F32 is the float32 form of Yoshida4.
func Yoshida4F32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return integrate32(2, mu, pos, vel, acc, softening, dt, steps)
}

// TripleJump6F32 is the float32 form of TripleJump6.
func TripleJump6F32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return integrate32(3, mu, pos, vel, acc, softening, dt, steps)
}

// TripleJump8F32 is the float32 form of TripleJump8.
func TripleJump8F32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return integrate32(4, mu, pos, vel, acc, softening, dt, steps)
}

// Accelerations fills acc with the accelerations of the bodies.
func Accelerations(mu []float64, pos [][3]float64, softening float64, acc [][3]float64) error {
	return call("mu mu_len pos pos_len softening acc acc_len", func(d *detail) C.int32_t {
		return C.rm_nbody_accelerations(pd(mu), n(mu), pd(pos), n(pos), C.double(softening), pd(acc), n(acc), d)
	})
}

// Energy returns the total energy of the system.
func Energy(mu []float64, pos, vel [][3]float64, softening float64) (float64, error) {
	var out C.double
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_energy(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), C.double(softening), &out, d)
	})
	return float64(out), err
}

// VirialRatio returns the virial ratio of the system.
func VirialRatio(mu []float64, pos, vel [][3]float64, softening float64) (float64, error) {
	var out C.double
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_virial_ratio(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), C.double(softening), &out, d)
	})
	return float64(out), err
}

// Momentum returns the total linear momentum.
func Momentum(mu []float64, vel [][3]float64) ([3]float64, error) {
	var out [3]float64
	err := call("mu mu_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_momentum(pd(mu), n(mu), pd(vel), n(vel), pd(out[:]), d)
	})
	return out, err
}

// AngularMomentum returns the total angular momentum.
func AngularMomentum(mu []float64, pos, vel [][3]float64) ([3]float64, error) {
	var out [3]float64
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_angular_momentum(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), pd(out[:]), d)
	})
	return out, err
}

// CenterOfMass returns the position and velocity of the center of mass.
func CenterOfMass(mu []float64, pos, vel [][3]float64) ([2][3]float64, error) {
	var out [2][3]float64
	err := call(pBodies+" out_pos out_vel", func(d *detail) C.int32_t {
		return C.rm_nbody_center_of_mass(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), pd(out[0][:]), pd(out[1][:]), d)
	})
	return out, err
}

// ToCenterOfMassFrame shifts pos and vel in place to the center-of-mass frame.
func ToCenterOfMassFrame(mu []float64, pos, vel [][3]float64) error {
	return call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_to_center_of_mass_frame(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), d)
	})
}

// MinFreeFallTime returns the shortest free-fall time of the bodies.
func MinFreeFallTime(mu []float64, pos [][3]float64) (float64, error) {
	var out C.double
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_free_fall_time(pd(mu), n(mu), pd(pos), n(pos), &out, d)
	})
	return float64(out), err
}

// MinCrossingTime returns the shortest crossing time of the bodies.
func MinCrossingTime(pos, vel [][3]float64) (float64, error) {
	var out C.double
	err := call("pos pos_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_crossing_time(pd(pos), n(pos), pd(vel), n(vel), &out, d)
	})
	return float64(out), err
}

// HillRadius returns the Hill radius of a body.
func HillRadius(a, e, muBody, muCentral float64) (float64, error) {
	var out C.double
	err := call("a e mu_body mu_central", func(d *detail) C.int32_t {
		return C.rm_nbody_hill_radius(C.double(a), C.double(e), C.double(muBody), C.double(muCentral), &out, d)
	})
	return float64(out), err
}

// ToJacobi writes the Jacobi coordinates of the bodies to outPos and outVel.
func ToJacobi(mu []float64, pos, vel, outPos, outVel [][3]float64) error {
	return call(pJacobi, func(d *detail) C.int32_t {
		return C.rm_nbody_to_jacobi(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), pd(outPos), n(outPos), pd(outVel), n(outVel), d)
	})
}

// FromJacobi writes the body coordinates of Jacobi arrays to outPos and outVel.
func FromJacobi(mu []float64, pos, vel, outPos, outVel [][3]float64) error {
	return call(pJacobi, func(d *detail) C.int32_t {
		return C.rm_nbody_from_jacobi(pd(mu), n(mu), pd(pos), n(pos), pd(vel), n(vel), pd(outPos), n(outPos), pd(outVel), n(outVel), d)
	})
}

// ClosestPair returns the first closest pair of bodies and their distance.
func ClosestPair(pos [][3]float64) (int, int, float64, error) {
	var i, j C.size_t
	var out C.double
	err := call("pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_closest_pair(pd(pos), n(pos), &i, &j, &out, d)
	})
	return int(i), int(j), float64(out), err
}

// LinearClosestApproach returns the time and distance of closest approach on straight lines.
func LinearClosestApproach(r1, v1, r2, v2 [3]float64, dt float64) ([2]float64, error) {
	var out [2]float64
	err := call("r1 v1 r2 v2 dt", func(d *detail) C.int32_t {
		return C.rm_nbody_linear_closest_approach(pd(r1[:]), pd(v1[:]), pd(r2[:]), pd(v2[:]), C.double(dt), pd(out[:]), d)
	})
	return out, err
}

// AccelerationsF32 is the float32 form of Accelerations.
func AccelerationsF32(mu []float32, pos [][3]float32, softening float32, acc [][3]float32) error {
	return call("mu mu_len pos pos_len softening acc acc_len", func(d *detail) C.int32_t {
		return C.rm_nbody_accelerations_f32(pf(mu), n(mu), pf(pos), n(pos), C.float(softening), pf(acc), n(acc), d)
	})
}

// EnergyF32 is the float32 form of Energy.
func EnergyF32(mu []float32, pos, vel [][3]float32, softening float32) (float32, error) {
	var out C.float
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_energy_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), C.float(softening), &out, d)
	})
	return float32(out), err
}

// VirialRatioF32 is the float32 form of VirialRatio.
func VirialRatioF32(mu []float32, pos, vel [][3]float32, softening float32) (float32, error) {
	var out C.float
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_virial_ratio_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), C.float(softening), &out, d)
	})
	return float32(out), err
}

// MomentumF32 is the float32 form of Momentum.
func MomentumF32(mu []float32, vel [][3]float32) ([3]float32, error) {
	var out [3]float32
	err := call("mu mu_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_momentum_f32(pf(mu), n(mu), pf(vel), n(vel), pf(out[:]), d)
	})
	return out, err
}

// AngularMomentumF32 is the float32 form of AngularMomentum.
func AngularMomentumF32(mu []float32, pos, vel [][3]float32) ([3]float32, error) {
	var out [3]float32
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_angular_momentum_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), pf(out[:]), d)
	})
	return out, err
}

// CenterOfMassF32 is the float32 form of CenterOfMass.
func CenterOfMassF32(mu []float32, pos, vel [][3]float32) ([2][3]float32, error) {
	var out [2][3]float32
	err := call(pBodies+" out_pos out_vel", func(d *detail) C.int32_t {
		return C.rm_nbody_center_of_mass_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), pf(out[0][:]), pf(out[1][:]), d)
	})
	return out, err
}

// ToCenterOfMassFrameF32 is the float32 form of ToCenterOfMassFrame.
func ToCenterOfMassFrameF32(mu []float32, pos, vel [][3]float32) error {
	return call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_to_center_of_mass_frame_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), d)
	})
}

// MinFreeFallTimeF32 is the float32 form of MinFreeFallTime.
func MinFreeFallTimeF32(mu []float32, pos [][3]float32) (float32, error) {
	var out C.float
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_free_fall_time_f32(pf(mu), n(mu), pf(pos), n(pos), &out, d)
	})
	return float32(out), err
}

// MinCrossingTimeF32 is the float32 form of MinCrossingTime.
func MinCrossingTimeF32(pos, vel [][3]float32) (float32, error) {
	var out C.float
	err := call("pos pos_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_crossing_time_f32(pf(pos), n(pos), pf(vel), n(vel), &out, d)
	})
	return float32(out), err
}

// HillRadiusF32 is the float32 form of HillRadius.
func HillRadiusF32(a, e, muBody, muCentral float32) (float32, error) {
	var out C.float
	err := call("a e mu_body mu_central", func(d *detail) C.int32_t {
		return C.rm_nbody_hill_radius_f32(C.float(a), C.float(e), C.float(muBody), C.float(muCentral), &out, d)
	})
	return float32(out), err
}

// ToJacobiF32 is the float32 form of ToJacobi.
func ToJacobiF32(mu []float32, pos, vel, outPos, outVel [][3]float32) error {
	return call(pJacobi, func(d *detail) C.int32_t {
		return C.rm_nbody_to_jacobi_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), pf(outPos), n(outPos), pf(outVel), n(outVel), d)
	})
}

// FromJacobiF32 is the float32 form of FromJacobi.
func FromJacobiF32(mu []float32, pos, vel, outPos, outVel [][3]float32) error {
	return call(pJacobi, func(d *detail) C.int32_t {
		return C.rm_nbody_from_jacobi_f32(pf(mu), n(mu), pf(pos), n(pos), pf(vel), n(vel), pf(outPos), n(outPos), pf(outVel), n(outVel), d)
	})
}

// ClosestPairF32 is the float32 form of ClosestPair.
func ClosestPairF32(pos [][3]float32) (int, int, float32, error) {
	var i, j C.size_t
	var out C.float
	err := call("pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_closest_pair_f32(pf(pos), n(pos), &i, &j, &out, d)
	})
	return int(i), int(j), float32(out), err
}

// LinearClosestApproachF32 is the float32 form of LinearClosestApproach.
func LinearClosestApproachF32(r1, v1, r2, v2 [3]float32, dt float32) ([2]float32, error) {
	var out [2]float32
	err := call("r1 v1 r2 v2 dt", func(d *detail) C.int32_t {
		return C.rm_nbody_linear_closest_approach_f32(pf(r1[:]), pf(v1[:]), pf(r2[:]), pf(v2[:]), C.float(dt), pf(out[:]), d)
	})
	return out, err
}
