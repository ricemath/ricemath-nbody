function out = changeover_weight_derivative(r, r_crit)
    % CHANGEOVER_WEIGHT_DERIVATIVE  Rice math n-body function changeover_weight_derivative (C export rm_nbody_changeover_weight_derivative).
    %
    %   out = ricemath.nbody.changeover_weight_derivative(r, r_crit)
    %
    % Inputs (real; scalars broadcast; a single input calls the _f32 export and gives single):
    %   r  a real array, one value per call; use one consistent set of units, with mu = G m.
    %   r_crit  a real array, one value per call; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  1 value(s) per call; shape of the input kept for one value, else 1-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('changeover_weight_derivative', r, r_crit);
end
