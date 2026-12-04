function out = kick(vel, acc, h)
    % KICK  Rice math n-body function kick (C export rm_nbody_kick).
    %
    %   out = ricemath.nbody.kick(vel, acc, h)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   acc  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   h  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: vel
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('kick', vel, acc, h);
end
