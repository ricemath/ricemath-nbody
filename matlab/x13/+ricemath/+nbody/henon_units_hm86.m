function result = henon_units_hm86(total_mass, virial_radius, g)
    % HENON_UNITS_HM86  Henon unit sizes from total mass, virial radius and G.
    %
    %   result = ricemath.nbody.henon_units_hm86(total_mass, virial_radius, g)
    %
    % Inputs: three positive finite scalars.
    % Outputs: result, a struct with length, mass and time.
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    none = zeros(0, 1, class(total_mass));
    o = ricemath_nbody_x13_run(2, none, [], [], [total_mass virial_radius g]);
    result = struct('length', o{1}(1), 'mass', o{1}(2), 'time', o{1}(3));
end
