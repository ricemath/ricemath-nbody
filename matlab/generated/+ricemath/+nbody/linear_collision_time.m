function varargout = linear_collision_time(r1, v1, r2, v2, radius_sum, dt)
    % LINEAR_COLLISION_TIME  Rice math n-body function linear_collision_time (C export rm_nbody_linear_collision_time).
    %
    %   out = ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)
    %   [out, err] = ricemath.nbody.linear_collision_time(r1, v1, r2, v2, radius_sum, dt)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   r1  real 3-by-N array; use consistent units, mu = G m.
    %   v1  real 3-by-N array; use consistent units, mu = G m.
    %   r2  real 3-by-N array; use consistent units, mu = G m.
    %   v2  real 3-by-N array; use consistent units, mu = G m.
    %   radius_sum  real scalar or broadcast array; use consistent units, mu = G m.
    %   dt  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  two rows: presence (0 or 1), time (zero when absent).
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('linear_collision_time', r1, v1, r2, v2, radius_sum, dt);
end
