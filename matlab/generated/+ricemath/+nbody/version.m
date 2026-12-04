function varargout = version()
    % VERSION  Rice math n-body function version (C export rm_nbody_version).
    %
    %   out = ricemath.nbody.version()
    %   [out, err] = ricemath.nbody.version()
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   none.
    % Outputs:
    %   out  character row vector.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('version');
end
