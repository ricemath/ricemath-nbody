package nbody

import "testing"

func TestKickAndDrift(t *testing.T) {
 v := [][3]float64{{1, 2, 3}, {}}
 Kick(v, [][3]float64{{2, 0, -2}, {1, 1, 1}}, 0.5)
 if v[0] != [3]float64{2, 2, 2} || v[1] != [3]float64{0.5, 0.5, 0.5} { t.Fatal(v) }
 p := [][3]float32{{0, 1, 2}}
 Drift(p, [][3]float32{{4, 4, -4}}, 0.25)
 if p[0] != [3]float32{1, 2, 1} { t.Fatal(p) }
}

func TestKickDriftShortSlices(t *testing.T) {
 for _, stage := range []func([][3]float64, [][3]float64, float64){Kick[float64], Drift[float64]} {
  v := [][3]float64{{1, 2, 3}, {4, 5, 6}}
  stage(v, [][3]float64{{2, 4, 6}}, -0.5)
  if v[0] != [3]float64{} || v[1] != [3]float64{4, 5, 6} { t.Fatal(v) }
  stage(nil, v, 1)
  stage(v, nil, 1)
 }
}
