function varargout = add(a, b)
    % ADD  Rice math n-body function add (C export rm_nbody_add).
    %
    %   out = ricemath.nbody.add(a, b)
    %   [out, err] = ricemath.nbody.add(a, b)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   a  real 3-by-N array; use consistent units, mu = G m.
    %   b  real 3-by-N array; use consistent units, mu = G m.
    % Outputs:
    %   out  3 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('add', a, b);
end
