function varargout = merge_pair(mu1, r1, v1, mu2, r2, v2)
    % MERGE_PAIR  Rice math n-body function merge_pair (C export rm_nbody_merge_pair).
    %
    %   out = ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)
    %   [out, err] = ricemath.nbody.merge_pair(mu1, r1, v1, mu2, r2, v2)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu1  real scalar or broadcast array; use consistent units, mu = G m.
    %   r1  real 3-by-N array; use consistent units, mu = G m.
    %   v1  real 3-by-N array; use consistent units, mu = G m.
    %   mu2  real scalar or broadcast array; use consistent units, mu = G m.
    %   r2  real 3-by-N array; use consistent units, mu = G m.
    %   v2  real 3-by-N array; use consistent units, mu = G m.
    % Outputs:
    %   out  7 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('merge_pair', mu1, r1, v1, mu2, r2, v2);
end
