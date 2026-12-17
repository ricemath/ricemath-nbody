package nbody

import "cmp"

// AccelerationsTiledNHP07 writes the softened pair sum into acc in blocks of tile sources; the
// block sums are added in order. It agrees with [Accelerations] to rounding; the bits differ.
//
// mu = G m is in L^3/t^2, pos and softening in L, acc in L/t^2.
// It checks mu, pos, acc length, softening, then tile (below 1), returning InvalidInputError.
// NoValueError denotes two bodies at one position with softening 0, or a result that is not
// finite. acc is unspecified after an error.
// Citation: Nyland, Harris and Prins 2007, "Fast N-Body Simulation with CUDA", GPU Gems 3;
// read: none; locator missing. Only the tile scheme is used.
func AccelerationsTiledNHP07[T Float](mu []T, pos [][3]T, softening T, tile int, acc [][3]T) error {
	err := cmp.Or(checkMu(mu), checkVectors("pos", pos, len(mu)), checkLen("acc", len(acc), len(mu)),
		checkSoftening(softening), inputError("tile", "must be at least 1", tile < 1))
	if err != nil {
		return err
	}
	for i := range pos {
		var total [3]T
		for first, end := 0, 0; first < len(mu); first = end {
			end = first + min(tile, len(mu)-first)
			var part [3]T
			for j := first; j < end; j++ {
				if j != i {
					pull(&part, mu[j], Sub(pos[j], pos[i]), softening*softening)
				}
			}
			total = Add(total, part)
		}
		if acc[i] = total; !finiteVector(total) {
			return &NoValueError{"coincident bodies with softening 0, or not finite"}
		}
	}
	return nil
}
