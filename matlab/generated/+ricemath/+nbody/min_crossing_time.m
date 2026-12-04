function out = min_crossing_time(pos, vel)
    % MIN_CROSSING_TIME  Rice math n-body function min_crossing_time (C export rm_nbody_min_crossing_time).
    %
    %   out = ricemath.nbody.min_crossing_time(pos, vel)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('min_crossing_time', pos, vel);
end
