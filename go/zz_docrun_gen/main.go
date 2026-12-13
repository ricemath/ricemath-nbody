package main

import (
	"fmt"

	nbody "ricemath.com/nbody"
)

var _ = nbody.Version

func ex0() {
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := [][3]float64{{0, -1, 0}, {-1, 0, 0}, {0.5, 0.5, 0}}
	h := 0.5
	nbody.Kick(vel, acc, h)
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex1() {
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	h := 0.5
	nbody.Drift(pos, vel, h)
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex2() {
	a := [3]float64{1, 2, 3}
	b := [3]float64{4, 5, 6}
	r := nbody.Add(a, b)
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex3() {
	a := [3]float64{1, 2, 3}
	b := [3]float64{4, 5, 6}
	r := nbody.Sub(a, b)
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex4() {
	s := 2
	a := [3]float64{1, 2, 3}
	r := nbody.Scale(s, a)
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex5() {
	a := [3]float64{1, 2, 3}
	b := [3]float64{4, 5, 6}
	r := nbody.Dot(a, b)
	fmt.Printf("%.6g\n", r)
}

func ex6() {
	a := [3]float64{1, 0, 0}
	b := [3]float64{0, 1, 0}
	r := nbody.Cross(a, b)
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex7() {
	a := [3]float64{3, 4, 0}
	r := nbody.Norm(a)
	fmt.Printf("%.6g\n", r)
}

func ex8() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	softening := 0.01
	acc := make([][3]float64, 3)
	err := nbody.Accelerations(mu, pos, softening, acc)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range acc {
		fmt.Printf("acc[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex9() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	softening := 0.01
	r, err := nbody.Energy(mu, pos, vel, softening)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex10() {
	mu := []float64{1, 0.001, 0.0005}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	r, err := nbody.Momentum(mu, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex11() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	r, err := nbody.AngularMomentum(mu, pos, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g %.6g\n", r[0], r[1], r[2])
}

func ex12() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	r, err := nbody.CenterOfMass(mu, pos, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g %.6g\n", r[0][0], r[0][1], r[0][2])
	fmt.Printf("%.6g %.6g %.6g\n", r[1][0], r[1][1], r[1][2])
}

func ex13() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	err := nbody.ToCenterOfMassFrame(mu, pos, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex14() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	r, err := nbody.MomentOfInertia(mu, pos)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex15() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	r, err := nbody.MomentOfInertiaRate(mu, pos, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex16() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	r, err := nbody.InertiaTensor(mu, pos)
	if err != nil {
		fmt.Println(err)
		return
	}
	for _, row := range r {
		fmt.Printf("%.6g %.6g %.6g\n", row[0], row[1], row[2])
	}
}

func ex17() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.Yoshida4(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex18() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.TripleJump6(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex19() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.TripleJump8(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex20() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.Suzuki4(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex21() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.Suzuki6(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex22() {
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	i, j, d, err := nbody.ClosestPair(pos)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%d %d %.6g\n", i, j, d)
}

func ex23() {
	r1 := [3]float64{0, 0, 0}
	v1 := [3]float64{1, 0, 0}
	r2 := [3]float64{10, 0.5, 0}
	v2 := [3]float64{-1, 0, 0}
	dt := 10
	r, err := nbody.LinearClosestApproach(r1, v1, r2, v2, dt)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g\n", r[0], r[1])
}

func ex24() {
	r1 := [3]float64{0, 0, 0}
	v1 := [3]float64{1, 0, 0}
	r2 := [3]float64{10, 0.5, 0}
	v2 := [3]float64{-1, 0, 0}
	radiusSum := 1
	dt := 10
	t, hit, err := nbody.LinearCollisionTime(r1, v1, r2, v2, radiusSum, dt)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %t\n", t, hit)
}

func ex25() {
	mu1 := 1
	r1 := [3]float64{0, 0, 0}
	v1 := [3]float64{1, 0, 0}
	mu2 := 0.5
	r2 := [3]float64{1, 0, 0}
	v2 := [3]float64{0, 1, 0}
	m, p, v, err := nbody.MergePair(mu1, r1, v1, mu2, r2, v2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", m)
	fmt.Printf("%.6g %.6g %.6g\n", p[0], p[1], p[2])
	fmt.Printf("%.6g %.6g %.6g\n", v[0], v[1], v[2])
}

func ex26() {
	r := 0.5
	rCrit := 1
	r, err := nbody.ChangeoverWeight(r, rCrit)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex27() {
	r := 0.5
	rCrit := 1
	r, err := nbody.ChangeoverWeightDerivative(r, rCrit)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex28() {
	a1 := 1
	a2 := 1.5
	mu1 := 0.001
	mu2 := 0.0005
	muCentral := 1
	r, err := nbody.MutualHillRadius(a1, a2, mu1, mu2, muCentral)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex29() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	outPos := make([][3]float64, 3)
	outVel := make([][3]float64, 3)
	err := nbody.ToJacobi(mu, pos, vel, outPos, outVel)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range outPos {
		fmt.Printf("out_pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range outVel {
		fmt.Printf("out_vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex30() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	outPos := make([][3]float64, 3)
	outVel := make([][3]float64, 3)
	err := nbody.FromJacobi(mu, pos, vel, outPos, outVel)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range outPos {
		fmt.Printf("out_pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range outVel {
		fmt.Printf("out_vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex31() {
	gm := 1
	pos := [3]float64{1, 0, 0}
	vel := [3]float64{0, 1, 0}
	dt := 0.5
	r, err := nbody.KeplerDrift(gm, pos, vel, dt)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g %.6g\n", r[0][0], r[0][1], r[0][2])
	fmt.Printf("%.6g %.6g %.6g\n", r[1][0], r[1][1], r[1][2])
}

func ex32() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	jpos := make([][3]float64, 3)
	jvel := make([][3]float64, 3)
	dt := 0.01
	steps := uint32(10)
	err := nbody.WisdomHolman(mu, pos, vel, acc, jpos, jvel, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex33() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.LeapfrogKdk(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex34() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.LeapfrogDkd(mu, pos, vel, acc, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex35() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	acc := make([][3]float64, 3)
	posC := make([][3]float64, 3)
	velC := make([][3]float64, 3)
	softening := 0.01
	dt := 0.01
	steps := uint32(10)
	err := nbody.LeapfrogKdkCompensated(mu, pos, vel, acc, posC, velC, softening, dt, steps)
	if err != nil {
		fmt.Println(err)
		return
	}
	for i, row := range pos {
		fmt.Printf("pos[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
	for i, row := range vel {
		fmt.Printf("vel[%d] = %.6g %.6g %.6g\n", i, row[0], row[1], row[2])
	}
}

func ex36() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	r, err := nbody.MinFreeFallTime(mu, pos)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex37() {
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	r, err := nbody.MinCrossingTime(pos, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex38() {
	a := 1
	e := 0.1
	muBody := 0.001
	muCentral := 1
	r, err := nbody.HillRadius(a, e, muBody, muCentral)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex39() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	softening := 0.01
	r, err := nbody.VirialRatio(mu, pos, vel, softening)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex40() {
	muPair := 1.001
	dr := [3]float64{1, 0, 0}
	dv := [3]float64{0, 1.1, 0.05}
	r, err := nbody.PairSemiMajorAxis(muPair, dr, dv)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex41() {
	muPair := 1.001
	dr := [3]float64{1, 0, 0}
	dv := [3]float64{0, 1.1, 0.05}
	r, err := nbody.PairEccentricity(muPair, dr, dv)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func ex42() {
	mu := []float64{1, 0.001, 0.0005}
	pos := [][3]float64{{0, 0, 0}, {1, 0, 0}, {0, 2, 0.1}}
	vel := [][3]float64{{0, 0, 0}, {0, 1, 0.05}, {-0.7, 0, 0}}
	r, err := nbody.MinPairPeriod(mu, pos, vel)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g\n", r)
}

func main() {
	ex0()
	fmt.Println("---")
	ex1()
	fmt.Println("---")
	ex2()
	fmt.Println("---")
	ex3()
	fmt.Println("---")
	ex4()
	fmt.Println("---")
	ex5()
	fmt.Println("---")
	ex6()
	fmt.Println("---")
	ex7()
	fmt.Println("---")
	ex8()
	fmt.Println("---")
	ex9()
	fmt.Println("---")
	ex10()
	fmt.Println("---")
	ex11()
	fmt.Println("---")
	ex12()
	fmt.Println("---")
	ex13()
	fmt.Println("---")
	ex14()
	fmt.Println("---")
	ex15()
	fmt.Println("---")
	ex16()
	fmt.Println("---")
	ex17()
	fmt.Println("---")
	ex18()
	fmt.Println("---")
	ex19()
	fmt.Println("---")
	ex20()
	fmt.Println("---")
	ex21()
	fmt.Println("---")
	ex22()
	fmt.Println("---")
	ex23()
	fmt.Println("---")
	ex24()
	fmt.Println("---")
	ex25()
	fmt.Println("---")
	ex26()
	fmt.Println("---")
	ex27()
	fmt.Println("---")
	ex28()
	fmt.Println("---")
	ex29()
	fmt.Println("---")
	ex30()
	fmt.Println("---")
	ex31()
	fmt.Println("---")
	ex32()
	fmt.Println("---")
	ex33()
	fmt.Println("---")
	ex34()
	fmt.Println("---")
	ex35()
	fmt.Println("---")
	ex36()
	fmt.Println("---")
	ex37()
	fmt.Println("---")
	ex38()
	fmt.Println("---")
	ex39()
	fmt.Println("---")
	ex40()
	fmt.Println("---")
	ex41()
	fmt.Println("---")
	ex42()
}
