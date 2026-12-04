function varargout = linear_closest_approach(r1, v1, r2, v2, dt)
    % LINEAR_CLOSEST_APPROACH  Rice math n-body function linear_closest_approach (C export rm_nbody_linear_closest_approach).
    %
    %   out = ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)
    %   [out, err] = ricemath.nbody.linear_closest_approach(r1, v1, r2, v2, dt)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   r1  real 3-by-N array; use consistent units, mu = G m.
    %   v1  real 3-by-N array; use consistent units, mu = G m.
    %   r2  real 3-by-N array; use consistent units, mu = G m.
    %   v2  real 3-by-N array; use consistent units, mu = G m.
    %   dt  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  2 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('linear_closest_approach', r1, v1, r2, v2, dt);
end
