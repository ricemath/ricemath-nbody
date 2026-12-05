function varargout = moment_of_inertia_rate(mu, pos, vel)
    % MOMENT_OF_INERTIA_RATE  Rice math n-body function moment_of_inertia_rate (C export rm_nbody_moment_of_inertia_rate).
    %
    %   out = ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)
    %   [out, err] = ricemath.nbody.moment_of_inertia_rate(mu, pos, vel)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('moment_of_inertia_rate', mu, pos, vel);
end
