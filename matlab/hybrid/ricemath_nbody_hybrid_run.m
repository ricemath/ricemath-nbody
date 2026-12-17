function [pos, vel, close] = ricemath_nbody_hybrid_run(method, mu, pos, vel, r_crit, dt, steps, a, b, c)
    % RICEMATH_NBODY_HYBRID_RUN  Check the inputs of a hybrid wrapper and call the MEX gateway.
    %
    % Inputs: method 1 (c99) or 2 (dll98), then the arguments of the wrapper.
    % Outputs: pos, vel (n-by-3) and close (n-by-1). Errors: ricemath:nbody:<kind name>.
    %
    % Copyright (c) 2026 Kevin J. Rice
    cls = 'double';
    if all(cellfun(@(x) isa(x, 'single'), {mu, pos, vel, r_crit}))
        cls = 'single';
    end
    n = numel(mu);
    if ~isequal(size(pos), [n 3]) || ~isequal(size(vel), [n 3]) || numel(r_crit) ~= n
        error('ricemath:nbody:invalid_input', 'pos and vel must be n-by-3, mu and r_crit n values');
    end
    flat = @(x) reshape(cast(full(x), cls).', [], 1);
    col = @(x) cast(full(x(:)), cls);
    [p, v, close] = ricemath_nbody_hybrid_mex(method, col(mu), flat(pos), flat(vel), col(r_crit), ...
                                              double(dt), double(steps), double(a), double(b), ...
                                              double(c));
    pos = reshape(p, 3, []).';
    vel = reshape(v, 3, []).';
end
