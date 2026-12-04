function out = linear_closest_approach(r1, v1, r2, v2, dt)
    % LINEAR_CLOSEST_APPROACH  Rice math n-body function linear_closest_approach (C export rm_nbody_linear_closest_approach).
    %
    %   out = ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   r1  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    %   v1  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    %   r2  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    %   v2  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    %   dt  real array, one value per call; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  2 value(s) per call; one value keeps the input shape, else 2-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('linear_closest_approach', r1, v1, r2, v2, dt);
end
