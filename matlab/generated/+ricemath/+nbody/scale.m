function out = scale(s, a)
    % SCALE  Rice math n-body function scale (C export rm_nbody_scale).
    %
    %   out = ricemath.nbody.scale(s, a)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   s  real array, one value per call; use one consistent set of units, with mu = G m.
    %   a  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  3 value(s) per call; one value keeps the input shape, else 3-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('scale', s, a);
end
