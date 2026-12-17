function result = from_physical(units, pos, vel)
    % FROM_PHYSICAL  Inverse of to_physical.
    %
    %   result = ricemath.nbody.from_physical(units, pos, vel)
    %
    % Inputs: units, a struct with length, mass and time; pos and vel (n-by-3).
    % Outputs: result, a struct with pos and vel (n-by-3).
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    o = ricemath_nbody_x13_run(5, zeros(size(pos, 1), 1, class(pos)), pos, vel, ...
                               [units.length units.mass units.time]);
    result = struct('pos', reshape(o{2}, 3, []).', 'vel', reshape(o{3}, 3, []).');
end
