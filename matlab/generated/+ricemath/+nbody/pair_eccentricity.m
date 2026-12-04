function out = pair_eccentricity(mu_pair, dr, dv)
    % PAIR_ECCENTRICITY  Rice math n-body function pair_eccentricity (C export rm_nbody_pair_eccentricity).
    %
    %   out = ricemath.nbody.pair_eccentricity(mu_pair, dr, dv)
    %
    % Inputs (real; scalars broadcast; a single input calls the _f32 export and gives single):
    %   mu_pair  a real array, one value per call; use one consistent set of units, with mu = G m.
    %   dr  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   dv  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  1 value(s) per call; shape of the input kept for one value, else 1-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('pair_eccentricity', mu_pair, dr, dv);
end
