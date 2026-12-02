package nbody_test

import (
	"errors"
	"fmt"

	nbody "github.com/ricemath/ricemath-nbody-rust/go"
)

// kepler is the system "kepler" of tests/fixtures/systems.tsv.
func kepler() ([]float64, [][3]float64, [][3]float64) {
	return []float64{1, 0.001}, [][3]float64{{0, 0, 0}, {1, 0, 0}}, [][3]float64{{0, 0, 0}, {0, 1.1, 0.05}}
}

func ExampleKick() {
	// docs:start
	mu, pos, vel := kepler()
	acc := make([][3]float64, len(mu))
	if err := nbody.Accelerations(mu, pos, 0, acc); err != nil {
		fmt.Println(err)
		return
	}
	nbody.Kick(vel, acc, 0.5)
	fmt.Printf("v1 = %.10g %.10g %.10g\n", vel[1][0], vel[1][1], vel[1][2])
	// docs:end

	// Output:
	// v1 = -0.5 1.1 0.05
}

func ExampleClosestPair() {
	_, pos, _ := kepler()
	i, j, d, err := nbody.ClosestPair(pos)
	fmt.Printf("pair %d %d distance %.10g error %v\n", i, j, d, err)
	// Output:
	// pair 0 1 distance 1 error <nil>
}

func ExampleAccelerations() {
	mu, pos, _ := kepler()
	acc := make([][3]float64, len(mu))
	err := nbody.Accelerations(mu, pos, 0, acc)
	fmt.Printf("a0 = %.10g %.10g %.10g\n", acc[0][0], acc[0][1], acc[0][2])
	fmt.Printf("a1 = %.10g %.10g %.10g\n", acc[1][0], acc[1][1], acc[1][2])
	fmt.Println(err)
	// Output:
	// a0 = 0.001 0 0
	// a1 = -1 0 0
	// <nil>
}

func ExampleMomentum() {
	mu, _, vel := kepler()
	p, err := nbody.Momentum(mu, vel)
	fmt.Printf("p = %.10g %.10g %.10g error %v\n", p[0], p[1], p[2], err)
	// Output:
	// p = 0 0.0011 5e-05 error <nil>
}

func Example_errors() {
	// docs:start
	err := nbody.Accelerations([]float64{}, [][3]float64{}, 0, [][3]float64{})
	var bad *nbody.InvalidInputError
	fmt.Println(errors.Is(err, nbody.ErrInvalidInput), errors.Is(err, nbody.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name %q: %s\n", bad.Name, err)
	}
	// docs:end

	// Output:
	// true false
	// name "mu": invalid input mu: must hold at least one body
}
