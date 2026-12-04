function out = mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
    % MUTUAL_HILL_RADIUS  Rice math n-body function mutual_hill_radius (C export rm_nbody_mutual_hill_radius).
    %
    %   out = ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   a1  real array, one value per call; use one consistent set of units, with mu = G m.
    %   a2  real array, one value per call; use one consistent set of units, with mu = G m.
    %   mu1  real array, one value per call; use one consistent set of units, with mu = G m.
    %   mu2  real array, one value per call; use one consistent set of units, with mu = G m.
    %   mu_central  real array, one value per call; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  1 value(s) per call; one value keeps the input shape, else 1-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('mutual_hill_radius', a1, a2, mu1, mu2, mu_central);
end
