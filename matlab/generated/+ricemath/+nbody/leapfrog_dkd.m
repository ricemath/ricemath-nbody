function out = leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)
    % LEAPFROG_DKD  Rice math n-body function leapfrog_dkd (C export rm_nbody_leapfrog_dkd).
    %
    %   out = ricemath.nbody.leapfrog_dkd(mu, pos, vel, acc, softening, dt, steps)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   acc  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   softening  real scalar or broadcast array; use consistent units, mu = G m.
    %   dt  real scalar or broadcast array; use consistent units, mu = G m.
    %   steps  integer step count in [0, 2^32); use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: pos, vel, acc
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('leapfrog_dkd', mu, pos, vel, acc, softening, dt, steps);
end
