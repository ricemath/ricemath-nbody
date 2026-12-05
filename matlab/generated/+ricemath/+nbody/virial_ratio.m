function varargout = virial_ratio(mu, pos, vel, softening)
    % VIRIAL_RATIO  Rice math n-body function virial_ratio (C export rm_nbody_virial_ratio).
    %
    %   out = ricemath.nbody.virial_ratio(mu, pos, vel, softening)
    %   [out, err] = ricemath.nbody.virial_ratio(mu, pos, vel, softening)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   softening  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('virial_ratio', mu, pos, vel, softening);
end
