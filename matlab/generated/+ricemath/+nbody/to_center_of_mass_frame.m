function out = to_center_of_mass_frame(mu, pos, vel)
    % TO_CENTER_OF_MASS_FRAME  Rice math n-body function to_center_of_mass_frame (C export rm_nbody_to_center_of_mass_frame).
    %
    %   out = ricemath.nbody.to_center_of_mass_frame(mu, pos, vel)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: pos, vel
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('to_center_of_mass_frame', mu, pos, vel);
end
