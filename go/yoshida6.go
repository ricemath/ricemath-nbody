package nbody

// Yoshida6 advances steps*dt with the order-6 seven-stage Yoshida composition of the
// DKD leapfrog, with weights w3, w2, w1, w0, w1, w2, w3 where w1=-1.17767998417887,
// w2=0.235573213359357, w3=0.784513610477560 and w0=1-2(w1+w2+w3) (Yoshida 1990, solution A),
// using seven force evaluations. Inner DKD drifts are merged as in Yoshida4.
// mu uses L^3/t^2, pos and softening L, vel L/t, acc L/t^2, dt t.
// InvalidInputError checks mu, pos, vel, acc length, softening, dt in order;
// NoValueError from a force may leave partially advanced state and scratch.
// Zero dt or steps only validates inputs; negative dt runs backward.
func Yoshida6[T Float](mu []T, pos, vel, acc [][3]T, softening, dt T, steps uint32) error {
	const (
		w1 = -1.17767998417887
		w2 = 0.235573213359357
		w3 = 0.784513610477560
		w0 = 1.315186320683906
	)
	weights := [...]float64{w3, w2, w1, w0, w1, w2, w3}
	return compose(mu, pos, vel, acc, softening, dt, steps, weights[:])
}
