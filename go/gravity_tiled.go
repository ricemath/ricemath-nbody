package nbody

// AccelerationsTiledNHP07 writes the accelerations of all bodies by the softened pair sum in
// blocks of tile sources: for each target the sources are taken tile by tile and the tile
// partial sums are added in tile order. The results agree with [Accelerations] to a few units
// of the rounding error; the bits differ.
//
// mu = G m is in L^3/t^2, pos and softening in L, acc in L/t^2.
// It checks mu, pos, acc length, softening, then tile (below 1), returning InvalidInputError.
// NoValueError denotes two bodies at one position with softening 0, or a result that is not
// finite. acc is unspecified after an error.
// Citation: Nyland, Harris and Prins 2007, "Fast N-Body Simulation with CUDA", GPU Gems 3;
// read: none; locator missing. Only the tile scheme is used.
func AccelerationsTiledNHP07[T Float](mu []T, pos [][3]T, softening T, tile int, acc [][3]T) error {
	if err := checkMu(mu); err != nil {
		return err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return err
	}
	if err := checkLen("acc", len(acc), len(mu)); err != nil {
		return err
	}
	if err := checkSoftening(softening); err != nil {
		return err
	}
	if err := inputError("tile", "must be at least 1", tile < 1); err != nil {
		return err
	}
	e2 := softening * softening
	for i := range pos {
		total, err := tiledSum(mu, pos, i, e2, tile)
		if err != nil {
			return err
		}
		if !isFinite(total[0]) || !isFinite(total[1]) || !isFinite(total[2]) {
			return &NoValueError{"acceleration is not finite"}
		}
		acc[i] = total
	}
	return nil
}

func tiledSum[T Float](mu []T, pos [][3]T, i int, e2 T, tile int) ([3]T, error) {
	var total [3]T
	for first, end := 0, 0; first < len(mu); first = end {
		end = first + min(tile, len(mu)-first)
		var part [3]T
		for j := first; j < end; j++ {
			if j == i {
				continue
			}
			d := Sub(pos[j], pos[i])
			d2, err := softenedDistance2(d, e2)
			if err != nil {
				return total, err
			}
			f := mu[j] / T(d2*sqrt(d2))
			for c, dc := range d {
				part[c] += T(f * dc)
			}
		}
		total = Add(total, part)
	}
	return total, nil
}
