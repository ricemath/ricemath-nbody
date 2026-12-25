# Method notes: tiled accelerations (src/gravity_tiled.rs)

## accelerations_tiled_nhp07
Calculates the same accelerations as `accelerations` with a different order of summation: for each body `i` the other bodies are split into tiles of `tile` bodies (the last tile can be shorter). Steps: check inputs (`tile >= 1`, else `InvalidInput`); for each body, for each tile, sum the pull `mu_j d / (|d|^2 + eps^2)^(3/2)` of the tile bodies except `i` into a partial vector, then add the partial vector to the total. `NoValue` for coincident bodies with `eps = 0` or a nonfinite part. Unlike `accelerations`, each pair is computed twice (once for each body), so results can differ from it by rounding. The paper that names the tile scheme was not read; the function is in the gap list.
