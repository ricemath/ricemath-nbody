function varargout = pair_semi_major_axis(mu_pair, dr, dv)
    % PAIR_SEMI_MAJOR_AXIS  Rice math n-body function pair_semi_major_axis (C export rm_nbody_pair_semi_major_axis).
    %
    %   out = ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)
    %   [out, err] = ricemath.nbody.pair_semi_major_axis(mu_pair, dr, dv)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu_pair  real scalar or broadcast array; use consistent units, mu = G m.
    %   dr  real 3-by-N array; use consistent units, mu = G m.
    %   dv  real 3-by-N array; use consistent units, mu = G m.
    % Outputs:
    %   out  1 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('pair_semi_major_axis', mu_pair, dr, dv);
end
