function out = drift(pos, vel, h)
    % DRIFT  Rice math n-body function drift (C export rm_nbody_drift).
    %
    %   out = ricemath.nbody.drift(pos, vel, h)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   h  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: pos
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('drift', pos, vel, h);
end
