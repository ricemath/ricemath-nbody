function varargout = inertia_tensor(mu, pos)
    % INERTIA_TENSOR  Rice math n-body function inertia_tensor (C export rm_nbody_inertia_tensor).
    %
    %   out = ricemath.nbody.inertia_tensor(mu, pos)
    %   [out, err] = ricemath.nbody.inertia_tensor(mu, pos)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('inertia_tensor', mu, pos);
end
