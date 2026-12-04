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
    use_single = false;
    for k = 1:numel(args)
        a = args{k};
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
            error('ricemath:nbody:invalid_input', '%s: argument %d must be a real numeric array', ...
                  name, k);
        end
        use_single = use_single || isa(a, 'single');
    end
    cls = 'double';
    if use_single
        cls = 'single';
    end
    for k = 1:numel(args)
        args{k} = cast(full(args{k}), cls);
    end
    result = ricemath_nbody_mex(name, args{:});
    if size(result, 1) == 1 && numel(result) > 1
        for k = 1:numel(args)
            if numel(args{k}) == numel(result)
                result = reshape(result, size(args{k}));
                break;
            end
        end
    end
end
