function out = kepler_drift(gm, pos, vel, dt)
    % KEPLER_DRIFT  Rice math n-body function kepler_drift (C export rm_nbody_kepler_drift).
    %
    %   out = ricemath.nbody.kepler_drift(gm, pos, vel, dt)
    %
    % Inputs (real; scalars broadcast; a single input calls the _f32 export and gives single):
    %   gm  a real array, one value per call; use one consistent set of units, with mu = G m.
    %   pos  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   vel  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   dt  a real array, one value per call; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  6 value(s) per call; shape of the input kept for one value, else 6-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('kepler_drift', gm, pos, vel, dt);
end
