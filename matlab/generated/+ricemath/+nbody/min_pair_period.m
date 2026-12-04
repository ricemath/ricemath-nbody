function varargout = min_pair_period(mu, pos, vel)
    % MIN_PAIR_PERIOD  Rice math n-body function min_pair_period (C export rm_nbody_min_pair_period).
    %
    %   out = ricemath.nbody.min_pair_period(mu, pos, vel)
    %   [out, err] = ricemath.nbody.min_pair_period(mu, pos, vel)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   mu  real vector, one value per body; use consistent units, mu = G m.
    %   pos  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    %   vel  real vector, three consecutive xyz values per body; use consistent units, mu = G m.
    % Outputs:
    %   out  column vector packed in this order: out
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('min_pair_period', mu, pos, vel);
end
