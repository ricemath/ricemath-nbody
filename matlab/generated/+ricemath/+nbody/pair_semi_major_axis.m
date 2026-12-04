function out = pair_semi_major_axis(mu_pair, dr, dv)
    % PAIR_SEMI_MAJOR_AXIS  Rice math n-body function pair_semi_major_axis (C export rm_nbody_pair_semi_major_axis).
    %
    %   out = ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu_pair  real array, one value per call; use one consistent set of units, with mu = G m.
    %   dr  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    %   dv  real 3-by-N array of vectors; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  1 value(s) per call; one value keeps the input shape, else 1-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('pair_semi_major_axis', mu_pair, dr, dv);
end
