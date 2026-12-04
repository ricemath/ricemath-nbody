function varargout = leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)
    % LEAPFROG_KDK_COMPENSATED  Rice math n-body function leapfrog_kdk_compensated (C export rm_nbody_leapfrog_kdk_compensated).
    %
    %   out = ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)
    %   [out, err] = ricemath.nbody.leapfrog_kdk_compensated(mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   acc  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   pos_c  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel_c  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   softening  real scalar or broadcast array; use consistent units, mu = G m.
    %   dt  real scalar or broadcast array; use consistent units, mu = G m.
    %   steps  integer step count in [0, 2^32); use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: pos, vel, acc, pos_c, vel_c
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('leapfrog_kdk_compensated', mu, pos, vel, acc, pos_c, vel_c, softening, dt, steps);
end
