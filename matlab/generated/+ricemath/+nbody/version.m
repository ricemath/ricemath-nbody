function v = version()
    % VERSION  Version text of the C library (rm_nbody_version).
    %
    %   v = ricemath.nbody.version()
    %
    % Outputs:
    %   v  character row vector, as in Cargo.toml.
    % Errors:
    %   none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    v = ricemath_nbody_mex('version');
end
