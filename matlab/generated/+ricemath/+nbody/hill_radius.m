function out = hill_radius(a, e, mu_body, mu_central)
    % HILL_RADIUS  Rice math n-body function hill_radius (C export rm_nbody_hill_radius).
    %
    %   out = ricemath.nbody.hill_radius(a, e, mu_body, mu_central)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   a  real scalar or broadcast array; use consistent units, mu = G m.
    %   e  real scalar or broadcast array; use consistent units, mu = G m.
    %   mu_body  real scalar or broadcast array; use consistent units, mu = G m.
    %   mu_central  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  1 value(s) per call.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('hill_radius', a, e, mu_body, mu_central);
end
