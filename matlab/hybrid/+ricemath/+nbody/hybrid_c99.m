function [pos, vel, close] = hybrid_c99(mu, pos, vel, r_crit, dt, steps, substeps)
    % HYBRID_C99  Hybrid encounter-switching integrator, changeover-function method.
    %
    %   [pos, vel, close] = ricemath.nbody.hybrid_c99(mu, pos, vel, r_crit, dt, steps, substeps)
    %
    % Inputs: mu and r_crit have one value per body; pos and vel are n-by-3, body 1 (row 1)
    % is central; dt is the step; steps is an integer; substeps is in 1 to 65535.
    % All four arrays single makes the call use the _f32 export, otherwise double.
    % Outputs: pos and vel after the steps (n-by-3); close is the n-by-1 work flag.
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [pos, vel, close] = ricemath_nbody_hybrid_run(1, mu, pos, vel, r_crit, dt, steps, substeps, 0, 0);
end
