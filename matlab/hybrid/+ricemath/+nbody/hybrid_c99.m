function result = hybrid_c99(bodies, dt, steps, substeps)
    % HYBRID_C99  Hybrid encounter-switching integrator, changeover-function method.
    %
    %   result = ricemath.nbody.hybrid_c99(bodies, dt, steps, substeps)
    %
    % Inputs: bodies is a struct with mu and r_crit (n values each) and pos and vel (n-by-3,
    % row 1 is the central body); dt is the step; steps is an integer; substeps is in 1 to 65535.
    % All four arrays single makes the call use the _f32 export, otherwise double.
    % Outputs: result is a struct with pos and vel (n-by-3) and close (n-by-1 work flag).
    % Errors: ricemath:nbody:<kind name>, as for the other functions.
    %
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_nbody_hybrid_run(1, bodies, dt, steps, [substeps 0 0]);
end
