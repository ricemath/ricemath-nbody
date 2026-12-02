package nbody

// Kick updates vel = vel + h*acc componentwise. vel uses L/t, acc L/t^2,
// and h time units. Inputs are unchecked; no errors are returned. Only entries
// up to the shorter slice length are updated; nonfinite arithmetic propagates.
func Kick[T Float](vel, acc [][3]T, h T) {
	for i := range vel {
		if i >= len(acc) {
			break
		}
		for j := range vel[i] {
			vel[i][j] = T(h*acc[i][j]) + vel[i][j]
		}
	}
}

// Drift updates pos = pos + h*vel componentwise. pos uses L, vel L/t,
// and h time units. Inputs are unchecked; no errors are returned. Only entries
// up to the shorter slice length are updated; nonfinite arithmetic propagates.
func Drift[T Float](pos, vel [][3]T, h T) {
	for i := range pos {
		if i >= len(vel) {
			break
		}
		for j := range pos[i] {
			pos[i][j] = T(h*vel[i][j]) + pos[i][j]
		}
	}
}
