package nbody

// Kick sets vel = vel+h*acc (vel: L/t, acc: L/t^2, h: t).
// Unchecked, with no errors; updates paired entries, propagating nonfinite values.
func Kick[T Float](vel, acc [][3]T, h T) {
	for i := 0; i < len(vel) && i < len(acc); i++ {
		for j := range vel[i] {
			vel[i][j] = T(h*acc[i][j]) + vel[i][j]
		}
	}
}

// Drift sets pos = pos+h*vel (pos: L, vel: L/t, h: t).
// Unchecked, with no errors; updates paired entries, propagating nonfinite values.
func Drift[T Float](pos, vel [][3]T, h T) { Kick(pos, vel, h) }
