function varargout = scale(s, a)
    % SCALE  Rice math n-body function scale (C export rm_nbody_scale).
    %
    %   out = ricemath.nbody.scale(s, a)
    %   [out, err] = ricemath.nbody.scale(s, a)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   s  real scalar or broadcast array; use consistent units, mu = G m.
    %   a  real 3-by-N array; use consistent units, mu = G m.
    % Outputs:
    %   out  3 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('scale', s, a);
end
