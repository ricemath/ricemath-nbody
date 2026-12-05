function varargout = to_jacobi(mu, pos, vel)
    % TO_JACOBI  Rice math n-body function to_jacobi (C export rm_nbody_to_jacobi).
    %
    %   out = ricemath.nbody.to_jacobi(mu, pos, vel)
    %   [out, err] = ricemath.nbody.to_jacobi(mu, pos, vel)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out_pos, out_vel
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('to_jacobi', mu, pos, vel);
end
