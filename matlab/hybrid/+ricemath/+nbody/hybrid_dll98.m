function [pos, vel, close] = hybrid_dll98(mu, pos, vel, r_crit, dt, steps, levels, substeps, ratio)
    % HYBRID_DLL98  Hybrid encounter-switching integrator, nested time-step method.
    %
    %   [pos, vel, close] = ricemath.nbody.hybrid_dll98(mu, pos, vel, r_crit, dt, steps, ...
    %                                                   levels, substeps, ratio)
    %
    % Inputs: as hybrid_c99; levels is at most 8, substeps at least 1, ratio in (0, 1).
    % Outputs: as hybrid_c99. Errors: ricemath:nbody:<kind name>.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [pos, vel, close] = ricemath_nbody_hybrid_run(2, mu, pos, vel, r_crit, dt, steps, levels, ...
                                                  substeps, ratio);
end
