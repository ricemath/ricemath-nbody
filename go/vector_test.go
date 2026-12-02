package nbody

import (
 "math"
 "testing"
)

func TestAddSubScaleDotCrossNorm(t *testing.T) {
 a, b := [3]float64{1, 2, 3}, [3]float64{-2, 0.5, 4}
 if Add(a,b) != [3]float64{-1,2.5,7} || Sub(a,b) != [3]float64{3,1.5,-1} || Scale(2,a) != [3]float64{2,4,6} { t.Fatal("vector helpers") }
 if Dot(a,b) != 11 || Cross(a,b) != [3]float64{6.5,-10,4.5} || Norm([3]float32{3,4,0}) != 5 { t.Fatal("products") }
 if !math.IsInf(Norm([3]float64{math.MaxFloat64,0,0}),1) || !math.IsNaN(Dot([3]float64{math.NaN(),0,0},b)) { t.Fatal("unchecked arithmetic") }
}
