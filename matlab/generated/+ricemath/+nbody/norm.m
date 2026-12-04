function out = norm(a)
    % NORM  Rice math n-body function norm (C export rm_nbody_norm).
    %
    %   out = ricemath.nbody.norm(a)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   a  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  1 value(s) per call; one value keeps the input shape, else 1-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('norm', a);
end
