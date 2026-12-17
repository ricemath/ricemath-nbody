function result = accelerations_tiled_nhp07(mu, pos, softening, tile)
    % ACCELERATIONS_TILED_NHP07  Tiled all-pairs accelerations (Nyland, Harris and Prins 2007 tile
    % scheme).
    %
    %   result = ricemath.nbody.accelerations_tiled_nhp07(mu, pos, softening, tile)
    %
    % Inputs: mu (n values, G m), pos (n-by-3), softening, tile (integer, at least 1). All arrays
    % single makes the call use the _f32 export.
    % Outputs: result, n-by-3 accelerations.
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    o = ricemath_nbody_x13_run(0, mu, pos, [], [softening tile 0]);
    result = reshape(o{1}, 3, []).';
end
