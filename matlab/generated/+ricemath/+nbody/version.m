function out = version()
    % VERSION  Rice math n-body function version (C export rm_nbody_version).
    %
    %   out = ricemath.nbody.version()
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   none.
    % Outputs:
    %   out  character row vector.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('version');
end
