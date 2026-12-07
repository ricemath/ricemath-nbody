//go:build cgo

package nbodycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_nbody_capi.a -ldl -lpthread -lm
#include "ricemath_nbody.h"

#define ARGS(T) const T *mu, size_t mu_len, T *pos, size_t pos_len, T *vel, size_t vel_len, T *acc, size_t acc_len, T s, T dt, uint32_t n, rm_nbody_error_detail *d
// Share the dispatch for both C precisions; token pasting selects the ABI symbol.
#define INTEGRATOR(NAME, T, SUFFIX) \
static int32_t NAME(int w, ARGS(T)) { \
	switch (w) { \
	case 0: return rm_nbody_leapfrog_kdk##SUFFIX(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d); \
	case 1: return rm_nbody_leapfrog_dkd##SUFFIX(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d); \
	case 2: return rm_nbody_yoshida4##SUFFIX(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d); \
	case 3: return rm_nbody_triple_jump6##SUFFIX(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d); \
	default: return rm_nbody_triple_jump8##SUFFIX(mu, mu_len, pos, pos_len, vel, vel_len, acc, acc_len, s, dt, n, d); \
	} \
}
INTEGRATOR(integ64, double, )
INTEGRATOR(integ32, float, _f32)
*/
import "C"

import (
	"fmt"
	"strings"

	nbody "github.com/ricemath/ricemath-nbody-rust/go"
)

type detail = C.rm_nbody_error_detail

func pd(s []float64) *C.double { return (*C.double)(base64(s)) }
func pf(s []float32) *C.float  { return (*C.float)(base32(s)) }

func pd3(s [][3]float64) *C.double { return (*C.double)(&base64v(s)[0]) }
func pf3(s [][3]float32) *C.float  { return (*C.float)(&base32v(s)[0]) }

func n[E any](s []E) C.size_t { return C.size_t(len(s)) }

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
		return C.integ64(w, pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(acc), n(acc), C.double(softening), C.double(dt), C.uint32_t(steps), d)
	})
}

func integrate32(w C.int, mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.integ32(w, pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(acc), n(acc), C.float(softening), C.float(dt), C.uint32_t(steps), d)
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
		return C.rm_nbody_accelerations(pd(mu), n(mu), pd3(pos), n(pos), C.double(softening), pd3(acc), n(acc), d)
	})
}

// Energy returns the total energy of the system.
func Energy(mu []float64, pos, vel [][3]float64, softening float64) (float64, error) {
	var out C.double
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_energy(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), C.double(softening), &out, d)
	})
	return float64(out), err
}

// VirialRatio returns the virial ratio of the system.
func VirialRatio(mu []float64, pos, vel [][3]float64, softening float64) (float64, error) {
	var out C.double
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_virial_ratio(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), C.double(softening), &out, d)
	})
	return float64(out), err
}

// Momentum returns the total linear momentum.
func Momentum(mu []float64, vel [][3]float64) ([3]float64, error) {
	var out [3]float64
	err := call("mu mu_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_momentum(pd(mu), n(mu), pd3(vel), n(vel), pd(out[:]), d)
	})
	return out, err
}

// AngularMomentum returns the total angular momentum.
func AngularMomentum(mu []float64, pos, vel [][3]float64) ([3]float64, error) {
	var out [3]float64
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_angular_momentum(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd(out[:]), d)
	})
	return out, err
}

// CenterOfMass returns the position and velocity of the center of mass.
func CenterOfMass(mu []float64, pos, vel [][3]float64) ([2][3]float64, error) {
	var out [2][3]float64
	err := call(pBodies+" out_pos out_vel", func(d *detail) C.int32_t {
		return C.rm_nbody_center_of_mass(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd(out[0][:]), pd(out[1][:]), d)
	})
	return out, err
}

// ToCenterOfMassFrame shifts pos and vel in place to the center-of-mass frame.
func ToCenterOfMassFrame(mu []float64, pos, vel [][3]float64) error {
	return call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_to_center_of_mass_frame(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), d)
	})
}

// MinFreeFallTime returns the shortest free-fall time of the bodies.
func MinFreeFallTime(mu []float64, pos [][3]float64) (float64, error) {
	var out C.double
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_free_fall_time(pd(mu), n(mu), pd3(pos), n(pos), &out, d)
	})
	return float64(out), err
}

// MinCrossingTime returns the shortest crossing time of the bodies.
func MinCrossingTime(pos, vel [][3]float64) (float64, error) {
	var out C.double
	err := call("pos pos_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_crossing_time(pd3(pos), n(pos), pd3(vel), n(vel), &out, d)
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
		return C.rm_nbody_to_jacobi(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(outPos), n(outPos), pd3(outVel), n(outVel), d)
	})
}

// FromJacobi writes the body coordinates of Jacobi arrays to outPos and outVel.
func FromJacobi(mu []float64, pos, vel, outPos, outVel [][3]float64) error {
	return call(pJacobi, func(d *detail) C.int32_t {
		return C.rm_nbody_from_jacobi(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(outPos), n(outPos), pd3(outVel), n(outVel), d)
	})
}

// ClosestPair returns the first closest pair of bodies and their distance.
func ClosestPair(pos [][3]float64) (first, second int, distance float64, err error) {
	var i, j C.size_t
	var out C.double
	err = call("pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_closest_pair(pd3(pos), n(pos), &i, &j, &out, d)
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
		return C.rm_nbody_accelerations_f32(pf(mu), n(mu), pf3(pos), n(pos), C.float(softening), pf3(acc), n(acc), d)
	})
}

// EnergyF32 is the float32 form of Energy.
func EnergyF32(mu []float32, pos, vel [][3]float32, softening float32) (float32, error) {
	var out C.float
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_energy_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), C.float(softening), &out, d)
	})
	return float32(out), err
}

// VirialRatioF32 is the float32 form of VirialRatio.
func VirialRatioF32(mu []float32, pos, vel [][3]float32, softening float32) (float32, error) {
	var out C.float
	err := call(pBodies+" softening", func(d *detail) C.int32_t {
		return C.rm_nbody_virial_ratio_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), C.float(softening), &out, d)
	})
	return float32(out), err
}

// MomentumF32 is the float32 form of Momentum.
func MomentumF32(mu []float32, vel [][3]float32) ([3]float32, error) {
	var out [3]float32
	err := call("mu mu_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_momentum_f32(pf(mu), n(mu), pf3(vel), n(vel), pf(out[:]), d)
	})
	return out, err
}

// AngularMomentumF32 is the float32 form of AngularMomentum.
func AngularMomentumF32(mu []float32, pos, vel [][3]float32) ([3]float32, error) {
	var out [3]float32
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_angular_momentum_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf(out[:]), d)
	})
	return out, err
}

// CenterOfMassF32 is the float32 form of CenterOfMass.
func CenterOfMassF32(mu []float32, pos, vel [][3]float32) ([2][3]float32, error) {
	var out [2][3]float32
	err := call(pBodies+" out_pos out_vel", func(d *detail) C.int32_t {
		return C.rm_nbody_center_of_mass_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf(out[0][:]), pf(out[1][:]), d)
	})
	return out, err
}

// ToCenterOfMassFrameF32 is the float32 form of ToCenterOfMassFrame.
func ToCenterOfMassFrameF32(mu []float32, pos, vel [][3]float32) error {
	return call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_to_center_of_mass_frame_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), d)
	})
}

// MinFreeFallTimeF32 is the float32 form of MinFreeFallTime.
func MinFreeFallTimeF32(mu []float32, pos [][3]float32) (float32, error) {
	var out C.float
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_free_fall_time_f32(pf(mu), n(mu), pf3(pos), n(pos), &out, d)
	})
	return float32(out), err
}

// MinCrossingTimeF32 is the float32 form of MinCrossingTime.
func MinCrossingTimeF32(pos, vel [][3]float32) (float32, error) {
	var out C.float
	err := call("pos pos_len vel vel_len", func(d *detail) C.int32_t {
		return C.rm_nbody_min_crossing_time_f32(pf3(pos), n(pos), pf3(vel), n(vel), &out, d)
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
		return C.rm_nbody_to_jacobi_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(outPos), n(outPos), pf3(outVel), n(outVel), d)
	})
}

// FromJacobiF32 is the float32 form of FromJacobi.
func FromJacobiF32(mu []float32, pos, vel, outPos, outVel [][3]float32) error {
	return call(pJacobi, func(d *detail) C.int32_t {
		return C.rm_nbody_from_jacobi_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(outPos), n(outPos), pf3(outVel), n(outVel), d)
	})
}

// ClosestPairF32 is the float32 form of ClosestPair.
func ClosestPairF32(pos [][3]float32) (first, second int, distance float32, err error) {
	var i, j C.size_t
	var out C.float
	err = call("pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_closest_pair_f32(pf3(pos), n(pos), &i, &j, &out, d)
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

// ChangeoverWeight returns the changeover weight of a pair at distance r.
func ChangeoverWeight(r, rCrit float64) (float64, error) {
	var out C.double
	err := call("r r_crit", func(d *detail) C.int32_t {
		return C.rm_nbody_changeover_weight(C.double(r), C.double(rCrit), &out, d)
	})
	return float64(out), err
}

// ChangeoverWeightDerivative returns the derivative of the changeover weight.
func ChangeoverWeightDerivative(r, rCrit float64) (float64, error) {
	var out C.double
	err := call("r r_crit", func(d *detail) C.int32_t {
		return C.rm_nbody_changeover_weight_derivative(C.double(r), C.double(rCrit), &out, d)
	})
	return float64(out), err
}

// MutualHillRadius returns the mutual Hill radius of two bodies.
func MutualHillRadius(a1, a2, mu1, mu2, muCentral float64) (float64, error) {
	var out C.double
	err := call("a1 a2 mu1 mu2 mu_central", func(d *detail) C.int32_t {
		return C.rm_nbody_mutual_hill_radius(C.double(a1), C.double(a2), C.double(mu1), C.double(mu2), C.double(muCentral), &out, d)
	})
	return float64(out), err
}

// LinearCollisionTime returns the time of the first contact on straight lines and whether it happens in [0, dt].
func LinearCollisionTime(r1, v1, r2, v2 [3]float64, radiusSum, dt float64) (time float64, hit bool, err error) {
	var present C.size_t
	var out C.double
	err = call("r1 v1 r2 v2 radius_sum dt", func(d *detail) C.int32_t {
		return C.rm_nbody_linear_collision_time(pd(r1[:]), pd(v1[:]), pd(r2[:]), pd(v2[:]), C.double(radiusSum), C.double(dt), &present, &out, d)
	})
	if err != nil || present == 0 {
		return 0, false, err
	}
	return float64(out), true, nil
}

// MergePair merges two bodies into one with the combined mu, position and velocity.
func MergePair(mu1 float64, r1, v1 [3]float64, mu2 float64, r2, v2 [3]float64) (mass float64, pos, vel [3]float64, err error) {
	var out [7]float64
	err = call("mu1 r1 v1 mu2 r2 v2", func(d *detail) C.int32_t {
		return C.rm_nbody_merge_pair(C.double(mu1), pd(r1[:]), pd(v1[:]), C.double(mu2), pd(r2[:]), pd(v2[:]), pd(out[:]), d)
	})
	if err != nil {
		return 0, pos, vel, err
	}
	copy(pos[:], out[1:4])
	copy(vel[:], out[4:7])
	return out[0], pos, vel, nil
}

// MomentOfInertia returns the moment of inertia of the bodies.
func MomentOfInertia(mu []float64, pos [][3]float64) (float64, error) {
	var out C.double
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_moment_of_inertia(pd(mu), n(mu), pd3(pos), n(pos), &out, d)
	})
	return float64(out), err
}

// MomentOfInertiaRate returns the time derivative of the moment of inertia.
func MomentOfInertiaRate(mu []float64, pos, vel [][3]float64) (float64, error) {
	var out C.double
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_moment_of_inertia_rate(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), &out, d)
	})
	return float64(out), err
}

// InertiaTensor returns the inertia tensor of the bodies.
func InertiaTensor(mu []float64, pos [][3]float64) ([3][3]float64, error) {
	var out [9]float64
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_inertia_tensor(pd(mu), n(mu), pd3(pos), n(pos), pd(out[:]), d)
	})
	var t [3][3]float64
	for i := range t {
		copy(t[i][:], out[3*i:3*i+3])
	}
	return t, err
}

// PairSemiMajorAxis returns the semi-major axis of a pair.
func PairSemiMajorAxis(muPair float64, dr, dv [3]float64) (float64, error) {
	var out C.double
	err := call("mu_pair dr dv", func(d *detail) C.int32_t {
		return C.rm_nbody_pair_semi_major_axis(C.double(muPair), pd(dr[:]), pd(dv[:]), &out, d)
	})
	return float64(out), err
}

// PairEccentricity returns the eccentricity of a pair.
func PairEccentricity(muPair float64, dr, dv [3]float64) (float64, error) {
	var out C.double
	err := call("mu_pair dr dv", func(d *detail) C.int32_t {
		return C.rm_nbody_pair_eccentricity(C.double(muPair), pd(dr[:]), pd(dv[:]), &out, d)
	})
	return float64(out), err
}

// MinPairPeriod returns the shortest pair period of the bodies.
func MinPairPeriod(mu []float64, pos, vel [][3]float64) (float64, error) {
	var out C.double
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_min_pair_period(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), &out, d)
	})
	return float64(out), err
}

// KeplerDrift advances one pair on a Kepler orbit and returns the position and velocity.
func KeplerDrift(gm float64, pos, vel [3]float64, dt float64) ([2][3]float64, error) {
	var out [6]float64
	err := call("gm pos vel dt", func(d *detail) C.int32_t {
		return C.rm_nbody_kepler_drift(C.double(gm), pd(pos[:]), pd(vel[:]), C.double(dt), pd(out[:]), d)
	})
	var r [2][3]float64
	copy(r[0][:], out[0:3])
	copy(r[1][:], out[3:6])
	return r, err
}

// WisdomHolman advances the system with the Rust wisdom_holman.
func WisdomHolman(mu []float64, pos, vel, acc, jpos, jvel [][3]float64, dt float64, steps uint32) error {
	return call("mu mu_len pos pos_len vel vel_len acc acc_len jpos jpos_len jvel jvel_len dt steps", func(d *detail) C.int32_t {
		return C.rm_nbody_wisdom_holman(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(acc), n(acc), pd3(jpos), n(jpos), pd3(jvel), n(jvel), C.double(dt), C.uint32_t(steps), d)
	})
}

// LeapfrogKdkCompensated advances the system with the Rust leapfrog_kdk_compensated.
func LeapfrogKdkCompensated(mu []float64, pos, vel, acc, posC, velC [][3]float64, softening, dt float64, steps uint32) error {
	return call("mu mu_len pos pos_len vel vel_len acc acc_len pos_c pos_c_len vel_c vel_c_len softening dt steps", func(d *detail) C.int32_t {
		return C.rm_nbody_leapfrog_kdk_compensated(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(acc), n(acc), pd3(posC), n(posC), pd3(velC), n(velC), C.double(softening), C.double(dt), C.uint32_t(steps), d)
	})
}

// Suzuki4 advances the system with the Rust suzuki4.
func Suzuki4(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.rm_nbody_suzuki4(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(acc), n(acc), C.double(softening), C.double(dt), C.uint32_t(steps), d)
	})
}

// Suzuki6 advances the system with the Rust suzuki6.
func Suzuki6(mu []float64, pos, vel, acc [][3]float64, softening, dt float64, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.rm_nbody_suzuki6(pd(mu), n(mu), pd3(pos), n(pos), pd3(vel), n(vel), pd3(acc), n(acc), C.double(softening), C.double(dt), C.uint32_t(steps), d)
	})
}

// ChangeoverWeightF32 returns the changeover weight of a pair at distance r.
func ChangeoverWeightF32(r, rCrit float32) (float32, error) {
	var out C.float
	err := call("r r_crit", func(d *detail) C.int32_t {
		return C.rm_nbody_changeover_weight_f32(C.float(r), C.float(rCrit), &out, d)
	})
	return float32(out), err
}

// ChangeoverWeightDerivativeF32 returns the derivative of the changeover weight.
func ChangeoverWeightDerivativeF32(r, rCrit float32) (float32, error) {
	var out C.float
	err := call("r r_crit", func(d *detail) C.int32_t {
		return C.rm_nbody_changeover_weight_derivative_f32(C.float(r), C.float(rCrit), &out, d)
	})
	return float32(out), err
}

// MutualHillRadiusF32 returns the mutual Hill radius of two bodies.
func MutualHillRadiusF32(a1, a2, mu1, mu2, muCentral float32) (float32, error) {
	var out C.float
	err := call("a1 a2 mu1 mu2 mu_central", func(d *detail) C.int32_t {
		return C.rm_nbody_mutual_hill_radius_f32(C.float(a1), C.float(a2), C.float(mu1), C.float(mu2), C.float(muCentral), &out, d)
	})
	return float32(out), err
}

// LinearCollisionTimeF32 returns the time of the first contact on straight lines and whether it happens in [0, dt].
func LinearCollisionTimeF32(r1, v1, r2, v2 [3]float32, radiusSum, dt float32) (time float32, hit bool, err error) {
	var present C.size_t
	var out C.float
	err = call("r1 v1 r2 v2 radius_sum dt", func(d *detail) C.int32_t {
		return C.rm_nbody_linear_collision_time_f32(pf(r1[:]), pf(v1[:]), pf(r2[:]), pf(v2[:]), C.float(radiusSum), C.float(dt), &present, &out, d)
	})
	if err != nil || present == 0 {
		return 0, false, err
	}
	return float32(out), true, nil
}

// MergePairF32 merges two bodies into one with the combined mu, position and velocity.
func MergePairF32(mu1 float32, r1, v1 [3]float32, mu2 float32, r2, v2 [3]float32) (mass float32, pos, vel [3]float32, err error) {
	var out [7]float32
	err = call("mu1 r1 v1 mu2 r2 v2", func(d *detail) C.int32_t {
		return C.rm_nbody_merge_pair_f32(C.float(mu1), pf(r1[:]), pf(v1[:]), C.float(mu2), pf(r2[:]), pf(v2[:]), pf(out[:]), d)
	})
	if err != nil {
		return 0, pos, vel, err
	}
	copy(pos[:], out[1:4])
	copy(vel[:], out[4:7])
	return out[0], pos, vel, nil
}

// MomentOfInertiaF32 returns the moment of inertia of the bodies.
func MomentOfInertiaF32(mu []float32, pos [][3]float32) (float32, error) {
	var out C.float
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_moment_of_inertia_f32(pf(mu), n(mu), pf3(pos), n(pos), &out, d)
	})
	return float32(out), err
}

// MomentOfInertiaRateF32 returns the time derivative of the moment of inertia.
func MomentOfInertiaRateF32(mu []float32, pos, vel [][3]float32) (float32, error) {
	var out C.float
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_moment_of_inertia_rate_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), &out, d)
	})
	return float32(out), err
}

// InertiaTensorF32 returns the inertia tensor of the bodies.
func InertiaTensorF32(mu []float32, pos [][3]float32) ([3][3]float32, error) {
	var out [9]float32
	err := call("mu mu_len pos pos_len", func(d *detail) C.int32_t {
		return C.rm_nbody_inertia_tensor_f32(pf(mu), n(mu), pf3(pos), n(pos), pf(out[:]), d)
	})
	var t [3][3]float32
	for i := range t {
		copy(t[i][:], out[3*i:3*i+3])
	}
	return t, err
}

// PairSemiMajorAxisF32 returns the semi-major axis of a pair.
func PairSemiMajorAxisF32(muPair float32, dr, dv [3]float32) (float32, error) {
	var out C.float
	err := call("mu_pair dr dv", func(d *detail) C.int32_t {
		return C.rm_nbody_pair_semi_major_axis_f32(C.float(muPair), pf(dr[:]), pf(dv[:]), &out, d)
	})
	return float32(out), err
}

// PairEccentricityF32 returns the eccentricity of a pair.
func PairEccentricityF32(muPair float32, dr, dv [3]float32) (float32, error) {
	var out C.float
	err := call("mu_pair dr dv", func(d *detail) C.int32_t {
		return C.rm_nbody_pair_eccentricity_f32(C.float(muPair), pf(dr[:]), pf(dv[:]), &out, d)
	})
	return float32(out), err
}

// MinPairPeriodF32 returns the shortest pair period of the bodies.
func MinPairPeriodF32(mu []float32, pos, vel [][3]float32) (float32, error) {
	var out C.float
	err := call(pBodies, func(d *detail) C.int32_t {
		return C.rm_nbody_min_pair_period_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), &out, d)
	})
	return float32(out), err
}

// KeplerDriftF32 advances one pair on a Kepler orbit and returns the position and velocity.
func KeplerDriftF32(gm float32, pos, vel [3]float32, dt float32) ([2][3]float32, error) {
	var out [6]float32
	err := call("gm pos vel dt", func(d *detail) C.int32_t {
		return C.rm_nbody_kepler_drift_f32(C.float(gm), pf(pos[:]), pf(vel[:]), C.float(dt), pf(out[:]), d)
	})
	var r [2][3]float32
	copy(r[0][:], out[0:3])
	copy(r[1][:], out[3:6])
	return r, err
}

// WisdomHolmanF32 advances the system with the Rust wisdom_holman.
func WisdomHolmanF32(mu []float32, pos, vel, acc, jpos, jvel [][3]float32, dt float32, steps uint32) error {
	return call("mu mu_len pos pos_len vel vel_len acc acc_len jpos jpos_len jvel jvel_len dt steps", func(d *detail) C.int32_t {
		return C.rm_nbody_wisdom_holman_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(acc), n(acc), pf3(jpos), n(jpos), pf3(jvel), n(jvel), C.float(dt), C.uint32_t(steps), d)
	})
}

// LeapfrogKdkCompensatedF32 advances the system with the Rust leapfrog_kdk_compensated.
func LeapfrogKdkCompensatedF32(mu []float32, pos, vel, acc, posC, velC [][3]float32, softening, dt float32, steps uint32) error {
	return call("mu mu_len pos pos_len vel vel_len acc acc_len pos_c pos_c_len vel_c vel_c_len softening dt steps", func(d *detail) C.int32_t {
		return C.rm_nbody_leapfrog_kdk_compensated_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(acc), n(acc), pf3(posC), n(posC), pf3(velC), n(velC), C.float(softening), C.float(dt), C.uint32_t(steps), d)
	})
}

// Suzuki4F32 advances the system with the Rust suzuki4.
func Suzuki4F32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.rm_nbody_suzuki4_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(acc), n(acc), C.float(softening), C.float(dt), C.uint32_t(steps), d)
	})
}

// Suzuki6F32 advances the system with the Rust suzuki6.
func Suzuki6F32(mu []float32, pos, vel, acc [][3]float32, softening, dt float32, steps uint32) error {
	return call(pInteg, func(d *detail) C.int32_t {
		return C.rm_nbody_suzuki6_f32(pf(mu), n(mu), pf3(pos), n(pos), pf3(vel), n(vel), pf3(acc), n(acc), C.float(softening), C.float(dt), C.uint32_t(steps), d)
	})
}
