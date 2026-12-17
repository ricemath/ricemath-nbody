function result = hybrid_dll98(bodies, dt, steps, shells)
    % HYBRID_DLL98  Hybrid encounter-switching integrator, nested time-step method.
    %
    %   result = ricemath.nbody.hybrid_dll98(bodies, dt, steps, shells)
    %
    % Inputs: as hybrid_c99, with shells = [levels substeps ratio]; levels is at most 8,
    % substeps at least 1, ratio in (0, 1).
    % Outputs: as hybrid_c99. Errors: ricemath:nbody:<kind name>.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if numel(shells) ~= 3
        error('ricemath:nbody:invalid_input', 'shells must be [levels substeps ratio]');
    end
    result = ricemath_nbody_hybrid_run(2, bodies, dt, steps, double(shells(:)).');
end
