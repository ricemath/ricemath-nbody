function result = henon_units_hm86(total_mass, virial_radius, g)
    % HENON_UNITS_HM86  Henon unit sizes from total mass, virial radius and G.
    %
    %   result = ricemath.nbody.henon_units_hm86(total_mass, virial_radius, g)
    %
    % Inputs: three positive finite scalars; each may be a scalar struct with value and std_dev.
    % Outputs: result, a struct with length, mass and time (with a struct input: value, std_dev,
    % gradient in each, and warnings).
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    given = {total_mass, virial_radius, g};
    if any(cellfun(@isstruct, given))
        result = ricemath_nbody_uncertain_call('henon_units_hm86', given);
        return
    end
    none = zeros(0, 1, class(total_mass));
    o = ricemath_nbody_x13_run(2, none, [], [], [total_mass virial_radius g]);
    result = struct('length', o{1}(1), 'mass', o{1}(2), 'time', o{1}(3));
end
