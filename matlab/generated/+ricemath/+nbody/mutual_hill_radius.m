function varargout = mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
    % MUTUAL_HILL_RADIUS  Rice math n-body function mutual_hill_radius (C export rm_nbody_mutual_hill_radius).
    %
    %   out = ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
    %   [out, err] = ricemath.nbody.mutual_hill_radius(a1, a2, mu1, mu2, mu_central)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   a1  real scalar or broadcast array; use consistent units, mu = G m.
    %   a2  real scalar or broadcast array; use consistent units, mu = G m.
    %   mu1  real scalar or broadcast array; use consistent units, mu = G m.
    %   mu2  real scalar or broadcast array; use consistent units, mu = G m.
    %   mu_central  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  1 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('mutual_hill_radius', a1, a2, mu1, mu2, mu_central);
end
