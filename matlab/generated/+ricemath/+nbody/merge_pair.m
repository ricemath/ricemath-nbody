function out = merge_pair(mu1, r1, v1, mu2, r2, v2)
    % MERGE_PAIR  Rice math n-body function merge_pair (C export rm_nbody_merge_pair).
    %
    %   out = ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)
    %
    % Inputs (real; scalars broadcast; a single input calls the _f32 export and gives single):
    %   mu1  a real array, one value per call; use one consistent set of units, with mu = G m.
    %   r1  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   v1  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   mu2  a real array, one value per call; use one consistent set of units, with mu = G m.
    %   r2  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   v2  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  7 value(s) per call; shape of the input kept for one value, else 7-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('merge_pair', mu1, r1, v1, mu2, r2, v2);
end
