function varargout = kepler_drift(gm, pos, vel, dt)
    % KEPLER_DRIFT  Rice math n-body function kepler_drift (C export rm_nbody_kepler_drift).
    %
    %   out = ricemath.nbody.kepler_drift(gm, pos, vel, dt)
    %   [out, err] = ricemath.nbody.kepler_drift(gm, pos, vel, dt)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   gm  real scalar or broadcast array; use consistent units, mu = G m.
    %   pos  real 3-by-N array; use consistent units, mu = G m.
    %   vel  real 3-by-N array; use consistent units, mu = G m.
    %   dt  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  6 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('kepler_drift', gm, pos, vel, dt);
end
