function varargout = changeover_weight_derivative(r, r_crit)
    % CHANGEOVER_WEIGHT_DERIVATIVE  Rice math n-body function changeover_weight_derivative (C export rm_nbody_changeover_weight_derivative).
    %
    %   out = ricemath.nbody.changeover_weight_derivative(r, r_crit)
    %   [out, err] = ricemath.nbody.changeover_weight_derivative(r, r_crit)
    %
    % Inputs (real; size 1 broadcasts; single input calls the _f32 export):
    %   r  real scalar or broadcast array; use consistent units, mu = G m.
    %   r_crit  real scalar or broadcast array; use consistent units, mu = G m.
    % Outputs:
    %   out  1 value(s) per call.
    %   err  [] on success; otherwise status, kind_name, message and set fields.
    % Errors:
    %   One output throws ricemath:nbody:<kind name>. Two outputs do not throw.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(nargout, 1)}] = ricemath_nbody_call('changeover_weight_derivative', r, r_crit);
end
