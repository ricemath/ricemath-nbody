function result = accelerations_tree_bh86(mu, pos, softening, theta)
    % ACCELERATIONS_TREE_BH86  Barnes-Hut tree accelerations (Barnes and Hut 1986); the work memory
    % is made inside.
    %
    %   result = ricemath.nbody.accelerations_tree_bh86(mu, pos, softening, theta)
    %
    % Inputs: mu (n values, G m), pos (n-by-3), softening, theta (opening angle).
    % Outputs: result, n-by-3 accelerations.
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    o = ricemath_nbody_x13_run(1, mu, pos, [], [softening theta 0]);
    result = reshape(o{1}, 3, []).';
end
