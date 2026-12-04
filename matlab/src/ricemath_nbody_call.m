function result = ricemath_nbody_call(name, varargin)
    % RICEMATH_NBODY_CALL  Call one function of the MEX gateway for a ricemath.nbody wrapper.
    %
    %   result = ricemath_nbody_call(name, arg1, arg2, ...)
    %
    % Inputs: real numeric arrays; a single input makes the call use the _f32 export.
    % Outputs: double or single; one value per call keeps the shape of the broadcast input.
    % Errors: ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    args = varargin;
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
    result = ricemath_nbody_mex(name, args{:});
    shaped = find(cellfun(@numel, args) == numel(result), 1);
    if size(result, 1) == 1 && numel(result) > 1 && ~isempty(shaped)
        result = reshape(result, size(args{shaped}));
    end
end
