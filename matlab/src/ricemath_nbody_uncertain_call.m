function result = ricemath_nbody_uncertain_call(name, args)
    % RICEMATH_NBODY_UNCERTAIN_CALL  Plain function with numbers that have an uncertainty.
    %
    %   result = ricemath_nbody_uncertain_call(name, args)
    %
    % Inputs: name, the function name; args, a cell with one entry for each input: a real
    % scalar (exact) or a scalar struct with the fields value and std_dev. The inputs count as
    % independent. A handle of the RiceMath uncertain library in a plain double cannot be
    % recognized here.
    % Outputs: result, a struct with value, std_dev and gradient (for henon_units_hm86 one such
    % struct in each of length, mass and time), warnings (a cell of near_limit texts) and
    % unavailable (a struct that maps an output name to its reason; an unavailable output is NaN).
    % Errors: ricemath:nbody:<kind name>; ricemath:nbody:invalid_input for a bad record or an
    % array of structs.
    %
    % Copyright (c) 2026 Kevin J. Rice
    [inputs, outputs] = layout_of(name);
    if numel(args) ~= numel(inputs)
        error('ricemath:nbody:invalid_input', '%s: expected %d arguments', name, numel(inputs));
    end
    [values, sds] = read_args(name, args, inputs);
    [value, sd, note, grad] = ricemath_nbody_uncertain_mex(name, values, sds);
    warnings = {};
    unavailable = struct();
    parts = cell(1, numel(outputs));
    for k = 1:numel(outputs)
        kind = mod(note(k), 256);
        if kind == 2
            unavailable.(outputs{k}) = 'the std_dev is not finite';
            parts{k} = struct('value', NaN, 'std_dev', NaN, 'gradient', NaN(1, numel(args)));
            continue
        end
        if kind == 1
            text = sprintf('near_limit: %s', inputs{floor(note(k) / 256)});
            if ~any(strcmp(warnings, text))
                warnings{end + 1} = text; %#ok<AGROW>
            end
        end
        parts{k} = struct('value', value(k), 'std_dev', sd(k), 'gradient', grad(k, :));
    end
    if numel(outputs) == 1
        result = parts{1};
    else
        result = cell2struct(parts, outputs, 2);
        result = result(1);
    end
    result.warnings = warnings;
    if ~isempty(fieldnames(unavailable))
        result.unavailable = unavailable;
    end
    for k = 1:numel(warnings)
        warning('ricemath:nbody:near_limit', '%s', warnings{k});
    end
end

function [inputs, outputs] = layout_of(name)
    % LAYOUT_OF  Input names and output names of one function.
    inputs = {'a', 'e', 'mu_body', 'mu_central'};
    outputs = {name};
    if strcmp(name, 'changeover_weight') || strcmp(name, 'changeover_weight_derivative')
        inputs = {'r', 'r_crit'};
    elseif strcmp(name, 'mutual_hill_radius')
        inputs = {'a1', 'a2', 'mu1', 'mu2', 'mu_central'};
    elseif strcmp(name, 'henon_units_hm86')
        inputs = {'total_mass', 'virial_radius', 'g'};
        outputs = {'length', 'mass', 'time'};
    end
end

function [values, sds] = read_args(name, args, inputs)
    % READ_ARGS  Values and standard deviations from numbers and scalar structs.
    values = zeros(1, numel(args));
    sds = zeros(1, numel(args));
    for k = 1:numel(args)
        arg = args{k};
        if isstruct(arg)
            if ~isscalar(arg) || ~isfield(arg, 'value') || ~isfield(arg, 'std_dev')
                error('ricemath:nbody:invalid_input', ...
                      ['%s: argument %s must be a scalar struct with value and std_dev ', ...
                       '(an array of structs is not supported)'], ...
                      name, inputs{k});
            end
            [values(k), sds(k)] = deal(double(arg.value), double(arg.std_dev));
        elseif isnumeric(arg) && isreal(arg) && isscalar(arg)
            values(k) = double(arg);
        else
            error('ricemath:nbody:invalid_input', ...
                  '%s: argument %s must be a real scalar or a struct', ...
                  name, inputs{k});
        end
    end
end
