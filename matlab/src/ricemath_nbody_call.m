function [result, err] = ricemath_nbody_call(name, varargin)
    % RICEMATH_NBODY_CALL  Call one function of the MEX gateway for a ricemath.nbody wrapper.
    %
    %   result = ricemath_nbody_call(name, arg1, arg2, ...)
    %   [result, err] = ricemath_nbody_call(name, arg1, arg2, ...)
    %
    % Inputs: real numeric arrays; a single input makes the call use the _f32 export.
    % One output throws on a C status. Two outputs do not: result is [] and err holds
    % status, kind_name, message and the set detail fields. err is [] on success.
    % The message uses the Rust Display wording.
    %
    % Copyright (c) 2026 Kevin J. Rice
    args = varargin;
    % A struct is looked for only when an argument is not a plain number.
    if any(cellfun(@(a) ~(isnumeric(a) || islogical(a)) && isstruct(a), args)) && ...
            any(strcmp(name, {'hill_radius', 'changeover_weight', ...
                              'changeover_weight_derivative', ...
                              'mutual_hill_radius', 'henon_units_hm86'}))
        result = ricemath_nbody_uncertain_call(name, args);
        return
    end
    cls = 'double';
    for k = 1:numel(args)
        if ~(isnumeric(args{k}) || islogical(args{k})) || ~isreal(args{k})
            error('ricemath:nbody:invalid_input', '%s: argument %d must be real', name, k);
        end
        if isa(args{k}, 'single')
            cls = 'single';
        end
    end
    args = cellfun(@(a) cast(full(a), cls), args, 'UniformOutput', false);
    if nargout > 1
        [result, err] = ricemath_nbody_mex(name, args{:});
    else
        result = ricemath_nbody_mex(name, args{:});
    end
    if isempty(result)
        return
    end
    shaped = find(cellfun(@numel, args) == numel(result), 1);
    if size(result, 1) == 1 && numel(result) > 1 && ~isempty(shaped)
        result = reshape(result, size(args{shaped}));
    end
end
