package nbody

import (
	"errors"
	"math"
	"testing"
)

// TestTouchingBodiesCollide checks the finding F8: a path whose smallest distance equals
// radius_sum is a collision at that time.
func TestTouchingBodiesCollide(t *testing.T) {
	got, hit, err := LinearCollisionTime([3]float64{-2, 1, 0}, [3]float64{1, 0, 0}, [3]float64{}, [3]float64{}, 1, 4)
	if err != nil || !hit || got != 2 {
		t.Fatalf("f64: got %v %v %v, want 2 true nil", got, hit, err)
	}
	g32, hit, err := LinearCollisionTime([3]float32{-2, 1, 0}, [3]float32{1, 0, 0}, [3]float32{}, [3]float32{}, 1, 4)
	if err != nil || !hit || g32 != 2 {
		t.Fatalf("f32: got %v %v %v, want 2 true nil", g32, hit, err)
	}
}

// TestOverflowIsNoValue checks the findings F6 and F7: an overflow of a valid input is
// NoValueError, and the state is unchanged.
func TestOverflowIsNoValue(t *testing.T) {
	big := math.MaxFloat64
	mu := []float64{1, 1}
	pos := [][3]float64{{big, 0, 0}, {-big, 0, 0}}
	vel := [][3]float64{{0, 0, 0}, {0, 0, 0}}
	if _, err := MomentOfInertia(mu, pos); !isNoValue(err) {
		t.Fatalf("MomentOfInertia: %v", err)
	}
	if _, err := InertiaTensor(mu, pos); !isNoValue(err) {
		t.Fatalf("InertiaTensor: %v", err)
	}
	if _, err := AngularMomentum(mu, pos, [][3]float64{{0, big, 0}, {0, big, 0}}); !isNoValue(err) {
		t.Fatalf("AngularMomentum: %v", err)
	}
	if _, err := MomentOfInertiaRate(mu, pos, [][3]float64{{big, 0, 0}, {-big, 0, 0}}); !isNoValue(err) {
		t.Fatalf("MomentOfInertiaRate: %v", err)
	}
	p2 := [][3]float64{{big, 0, 0}, {big, 0, 0}}
	if _, err := CenterOfMass([]float64{big, big}, p2, vel); !isNoValue(err) {
		t.Fatalf("CenterOfMass: %v", err)
	}
	before := [][3]float64{{big, 0, 0}, {-big, 0, 0}}
	p3 := [][3]float64{{big, 0, 0}, {-big, 0, 0}}
	v3 := [][3]float64{{-big, 0, 0}, {big, 0, 0}}
	if err := ToCenterOfMassFrame([]float64{1, 3}, p3, v3); !isNoValue(err) || p3[0] != before[0] || p3[1] != before[1] {
		t.Fatalf("ToCenterOfMassFrame: %v %v", err, p3)
	}
	for name, run := range map[string]func(p, v, a [][3]float64) error{
		"kdk": func(p, v, a [][3]float64) error { return LeapfrogKdk(mu, p, v, a, 0.1, big, 1) },
		"dkd": func(p, v, a [][3]float64) error { return LeapfrogDkd(mu, p, v, a, 0.1, big, 1) },
		"y4":  func(p, v, a [][3]float64) error { return Yoshida4(mu, p, v, a, 0.1, big, 1) },
	} {
		p := [][3]float64{{-0.5, 0, 0}, {0.5, 0, 0}}
		v := [][3]float64{{0, 8, 0}, {0, -8, 0}}
		a := make([][3]float64, 2)
		p0, v0 := append([][3]float64(nil), p...), append([][3]float64(nil), v...)
		if err := run(p, v, a); !isNoValue(err) || p[0] != p0[0] || p[1] != p0[1] || v[0] != v0[0] || v[1] != v0[1] {
			t.Fatalf("%s: %v %v %v", name, err, p, v)
		}
	}
}

func isNoValue(err error) bool {
	return errors.Is(err, ErrNoValue)
}
