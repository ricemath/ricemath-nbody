function varargout = wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)
    % WISDOM_HOLMAN  Rice math n-body function wisdom_holman (C export rm_nbody_wisdom_holman).
    %
    %   out = ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)
    %   [out, err] = ricemath.nbody.wisdom_holman(mu, pos, vel, acc, jpos, jvel, dt, steps)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   acc  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   jpos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   jvel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   dt  real scalar or broadcast array; use consistent units, mu = G m.
    %   steps  integer step count in [0, 2^32); use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: pos, vel, acc, jpos, jvel
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('wisdom_holman', mu, pos, vel, acc, jpos, jvel, dt, steps);
end
