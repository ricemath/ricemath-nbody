function out = inertia_tensor(mu, pos)
    % INERTIA_TENSOR  Rice math n-body function inertia_tensor (C export rm_nbody_inertia_tensor).
    %
    %   out = ricemath.nbody.inertia_tensor(mu, pos)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('inertia_tensor', mu, pos);
end
