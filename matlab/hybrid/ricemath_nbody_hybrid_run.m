function result = ricemath_nbody_hybrid_run(method, bodies, dt, steps, extra)
    % RICEMATH_NBODY_HYBRID_RUN  Check the inputs of a hybrid wrapper and call the MEX gateway.
    %
    % Inputs: method 1 (c99) or 2 (dll98); bodies, dt, steps as the wrappers; extra, 3 values.
    % Outputs: result with pos, vel (n-by-3) and close (n-by-1).
    % Errors: ricemath:nbody:<kind name>.
    %
    % Copyright (c) 2026 Kevin J. Rice
    names = {'mu', 'pos', 'vel', 'r_crit'};
    if ~isstruct(bodies) || ~all(isfield(bodies, names))
        error('ricemath:nbody:invalid_input', 'bodies needs the fields mu, pos, vel and r_crit');
    end
    f = cellfun(@(s) bodies.(s), names, 'UniformOutput', false);
    cls = 'double';
    if all(cellfun(@(x) isa(x, 'single'), f))
        cls = 'single';
    end
    n = numel(f{1});
    if ~isequal(size(f{2}), [n 3]) || ~isequal(size(f{3}), [n 3]) || numel(f{4}) ~= n
        error('ricemath:nbody:invalid_input', 'pos and vel must be n-by-3, mu and r_crit n values');
    end
    flat = @(x) reshape(cast(full(x), cls).', [], 1);
    col = @(x) cast(full(x(:)), cls);
    [p, v, flags] = ricemath_nbody_hybrid_mex(method, col(f{1}), flat(f{2}), flat(f{3}), ...
                                              col(f{4}), double(dt), double(steps), ...
                                              extra(1), extra(2), extra(3));
    result = struct('pos', reshape(p, 3, []).', 'vel', reshape(v, 3, []).', 'close', flags);
end
