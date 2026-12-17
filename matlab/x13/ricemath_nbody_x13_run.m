function out = ricemath_nbody_x13_run(kind, mu, pos, vel, p)
    % RICEMATH_NBODY_X13_RUN  Check the inputs of an x13 wrapper and call the MEX gateway.
    %
    % Inputs: kind 0 to 5 as the gateway; mu (n values), pos and vel (n-by-3, or empty) and p, 3
    % values.
    % Outputs: out, a cell of the gateway results with the arrays reshaped to n-by-3.
    % Errors: ricemath:nbody:<kind name>.
    %
    % Copyright (c) 2026 Kevin J. Rice
    n = numel(mu);
    bad = @(x) ~isempty(x) && ~isequal(size(x), [n 3]);
    if bad(pos) || bad(vel)
        error('ricemath:nbody:invalid_input', 'pos and vel must be n-by-3 and mu n values');
    end
    cls = 'double';
    given = {mu, pos, vel};
    given = given(~cellfun(@isempty, given));
    issingle = cellfun(@(x) isa(x, 'single'), given);
    if (isempty(given) && isa(p(1), 'single')) || (~isempty(given) && all(issingle))
        cls = 'single';
    end
    flat = @(x) reshape(cast(full(x), cls).', [], 1);
    col = @(x) cast(full(x(:)), cls);
    out = cell(1, 4);
    [out{:}] = ricemath_nbody_x13_mex(kind, col(mu), flat(pos), flat(vel), p(1), p(2), p(3));
end
