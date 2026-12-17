function result = to_henon_hm86(mu, pos, vel)
    % TO_HENON_HM86  Shift to the center-of-mass frame and scale to Henon units.
    %
    %   result = ricemath.nbody.to_henon_hm86(mu, pos, vel)
    %
    % Inputs: mu (n values, G m), pos and vel (n-by-3).
    % Outputs: result, a struct with units (length, mass, time as a struct) and the scaled mu, pos,
    % vel.
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    o = ricemath_nbody_x13_run(3, mu, pos, vel, [0 0 0]);
    result = struct('units', struct('length', o{1}(1), 'mass', o{1}(2), 'time', o{1}(3)), ...
                    'mu', o{4}, 'pos', reshape(o{2}, 3, []).', 'vel', reshape(o{3}, 3, []).');
end
