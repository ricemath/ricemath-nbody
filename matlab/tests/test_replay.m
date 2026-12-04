function test_replay()
    % TEST_REPLAY  Replay native fixture_results lines through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

function path = result_path()
    % RESULT_PATH  The native TSV named by RICEMATH_NBODY_RESULTS.
    path = getenv('RICEMATH_NBODY_RESULTS');
    if isempty(path)
        error('ricemath:nbody:invalid_input', ...
            'RICEMATH_NBODY_RESULTS is not set: it must name fixture_results.tsv');
    end
    if exist(path, 'file') ~= 2
        error('ricemath:nbody:invalid_input', ...
            'RICEMATH_NBODY_RESULTS names %s, which is not a file', path);
    end
end

function report = replay_file()
    % REPLAY_FILE  Compare every R line; the count must equal END.
    lines = strsplit(fileread(result_path()), '\n');
    report = struct('rows', 0, 'errors', 0, 'end_count', NaN, ...
        'differences', {{}}, 'missing', {{}});
    seen = struct();
    ended = false;
    for k = 1:numel(lines)
        line = lines{k};
        if isempty(line)
            continue
        end
        if strncmp(line, 'END ', 4)
            report.end_count = take_end(line, ended);
            ended = true;
            continue
        end
        if ended
            error('data after END line');
        end
        [report, seen] = take_row(report, line, seen);
    end
    if ~ended
        error('missing END line');
    end
    report.missing = missing_names(seen);
end

function count = take_end(line, ended)
    % TAKE_END  Parse one END <count> line.
    if ended
        error('duplicate END line');
    end
    count = str2double(strtrim(line(5:end)));
    if isnan(count)
        error('the last line is not END <count>');
    end
end

function [report, seen] = take_row(report, line, seen)
    % TAKE_ROW  Replay one eight-field R line and keep the first ten differences.
    fields = strsplit(line, '\t');
    if numel(fields) ~= 8 || ~strcmp(fields{1}, 'R')
        error('expected an eight-field R line');
    end
    report.rows = report.rows + 1;
    key = [fields{2} '_' fields{3}];
    if isfield(seen, key)
        seen.(key) = seen.(key) + 1;
    else
        seen.(key) = 1;
    end
    diff = compare_row(fields, report.rows);
    if ~isempty(diff)
        report.errors = report.errors + 1;
        if numel(report.differences) < 10
            report.differences{end + 1} = diff;
        end
    end
end

function diff = compare_row(fields, line_no)
    % COMPARE_ROW  Status, detail field and result bits of one public call.
    name = fields{3};
    values = decode_bits(fields{5});
    [tokens, ~] = layout_of(name);
    if strcmp(fields{2}, 'f32')
        values = round_f32_except(values, integer_positions(tokens));
    elseif ~strcmp(fields{2}, 'f64')
        error('unknown precision %s', fields{2});
    end
    args = matlab_args(name, values, fields{2});
    fun = str2func(['ricemath.nbody.' name]);
    diff = '';
    try
        [result, err] = fun(args{:});
    catch thrown
        diff = sprintf('line %d function %s: %s', line_no, name, thrown.message);
        return
    end
    [got_status, got_detail, got_bits] = outcome_of(result, err, fields{2});
    want = translate_status(name, str2double(fields{7}), fields{8});
    if got_status ~= want
        diff = sprintf('line %d function %s: status %g, native %g', ...
            line_no, name, got_status, want);
    elseif ~strcmp(got_detail, fields{8})
        diff = sprintf('line %d function %s: detail %s, native %s', ...
            line_no, name, got_detail, fields{8});
    elseif ~strcmp(got_bits, fields{6})
        diff = sprintf('line %d function %s: bits differ', line_no, name);
    end
end

function [status, detail, bits] = outcome_of(result, err, precision)
    % OUTCOME_OF  Two-output form: empty err is success and an empty field is none.
    if isempty(err)
        status = 0;
        detail = '-';
        bits = bits_of(result, precision);
        return
    end
    status = err.status;
    if ~isfield(err, 'field') || isempty(err.field)
        detail = '-';
    else
        detail = err.field;
    end
    bits = '-';
end

function values = decode_bits(text)
    % DECODE_BITS  A dash field is an empty list, not a hexadecimal number.
    if strcmp(text, '-')
        values = zeros(0, 1);
        return
    end
    parts = strsplit(text, ',');
    if ~all(cellfun(@(s) numel(s) == 16, parts))
        error('invalid f64 bits');
    end
    values = hex2num(char(parts(:)));
    values = values(:);
end

function values = round_f32_except(values, integers)
    % ROUND_F32_EXCEPT  Round float arguments to f32; leave counts and steps.
    mask = true(size(values));
    if ~isempty(integers)
        mask(integers) = false;
    end
    values(mask) = double(single(values(mask)));
end

function text = bits_of(values, precision)
    % BITS_OF  Lower-case f64 hex of the result, promoting f32; NaN by bits.
    if isempty(values)
        text = '-';
        return
    end
    col = values(:);
    if strcmp(precision, 'f32') || isa(col, 'single')
        col = double(col);
    end
    hexrows = lower(num2hex(col));
    if size(hexrows, 1) == 1
        text = hexrows;
        return
    end
    text = strjoin(cellstr(hexrows), ',');
end

function args = matlab_args(name, values, precision)
    % MATLAB_ARGS  Public wrapper arguments from the native flat argument list.
    [tokens, publics] = layout_of(name);
    named = struct();
    pos = 1;
    n = 0;
    for k = 1:numel(tokens)
        tok = tokens{k};
        if strcmp(tok, 'n')
            n = values(pos);
            pos = pos + 1;
            continue
        end
        parts = strsplit(tok, ':');
        width = take_width(parts{1}, n);
        named.(parts{2}) = take_values(values, pos, width, parts{1});
        pos = pos + width;
    end
    if pos ~= numel(values) + 1
        error('%s: unused Rust input values', name);
    end
    args = cell(1, numel(publics));
    for k = 1:numel(publics)
        args{k} = named.(publics{k});
        if strcmp(precision, 'f32')
            args{k} = single(args{k});
        end
    end
end

function width = take_width(kind, n)
    % TAKE_WIDTH  How many flat values one token consumes.
    if strcmp(kind, 'm')
        width = n;
    elseif strcmp(kind, 'a')
        width = 3 * n;
    elseif strcmp(kind, 'x')
        width = 3;
    else
        width = 1;
    end
end

function chunk = take_values(values, pos, width, kind)
    % TAKE_VALUES  A column, or a 3-by-1 array when the MEX kind is v.
    chunk = values(pos:pos + width - 1);
    chunk = chunk(:);
    if strcmp(kind, 'x')
        chunk = reshape(chunk, 3, 1);
    end
end

function [tokens, publics] = layout_of(name)
    % LAYOUT_OF  Wire tokens and the MATLAB argument order of one function.
    persistent rows
    if isempty(rows)
        rows = layout_rows();
    end
    if ~isfield(rows, name)
        error('unknown function %s', name);
    end
    pieces = strsplit(rows.(name), '|');
    tokens = strsplit(pieces{1}, ' ');
    publics = strsplit(pieces{2}, ' ');
end

function idx = integer_positions(tokens)
    % INTEGER_POSITIONS  Flat indices of n and steps, which stay f64.
    idx = [];
    at = 1;
    for k = 1:numel(tokens)
        tok = tokens{k};
        if strcmp(tok, 'n') || strncmp(tok, 'i:', 2)
            idx(end + 1) = at; %#ok<AGROW>
        end
        head = tok(1);
        if head == 'n' || head == 's' || head == 'i'
            at = at + 1;
        else
            break
        end
    end
end

function rows = layout_rows()
    % LAYOUT_ROWS  Native wire order, then the public MATLAB argument order.
    step = ['n s:softening s:dt i:steps m:mu a:pos a:vel a:acc|' ...
        'mu pos vel acc softening dt steps'];
    rows.accelerations = 'n s:softening m:mu a:pos|mu pos softening';
    rows.energy = 'n s:softening m:mu a:pos a:vel|mu pos vel softening';
    rows.momentum = 'n m:mu a:vel|mu vel';
    rows.angular_momentum = 'n m:mu a:pos a:vel|mu pos vel';
    rows.center_of_mass = 'n m:mu a:pos a:vel|mu pos vel';
    rows.to_center_of_mass_frame = 'n m:mu a:pos a:vel|mu pos vel';
    rows.min_free_fall_time = 'n m:mu a:pos|mu pos';
    rows.min_crossing_time = 'n a:pos a:vel|pos vel';
    rows.hill_radius = 's:a s:e s:mu_body s:mu_central|a e mu_body mu_central';
    rows.virial_ratio = 'n s:softening m:mu a:pos a:vel|mu pos vel softening';
    rows.leapfrog_kdk = step;
    rows.leapfrog_dkd = step;
    rows.yoshida4 = step;
    rows.triple_jump6 = step;
    rows.triple_jump8 = step;
    rows.suzuki4 = step;
    rows.suzuki6 = step;
    rows.to_jacobi = 'n m:mu a:pos a:vel|mu pos vel';
    rows.from_jacobi = 'n m:mu a:pos a:vel|mu pos vel';
    rows.closest_pair = 'n a:pos|pos';
    rows.linear_closest_approach = 'x:r1 x:v1 x:r2 x:v2 s:dt|r1 v1 r2 v2 dt';
    rows.kick = 'n s:h a:vel a:acc|vel acc h';
    rows.drift = 'n s:h a:pos a:vel|pos vel h';
    rows.add = 'x:a x:b|a b';
    rows.sub = 'x:a x:b|a b';
    rows.scale = 's:s x:a|s a';
    rows.dot = 'x:a x:b|a b';
    rows.cross = 'x:a x:b|a b';
    rows.norm = 'x:a|a';
    rows.linear_collision_time = ...
        'x:r1 x:v1 x:r2 x:v2 s:radius_sum s:dt|r1 v1 r2 v2 radius_sum dt';
    rows.merge_pair = 's:mu1 x:r1 x:v1 s:mu2 x:r2 x:v2|mu1 r1 v1 mu2 r2 v2';
    rows.changeover_weight = 's:r s:r_crit|r r_crit';
    rows.changeover_weight_derivative = 's:r s:r_crit|r r_crit';
    rows.mutual_hill_radius = ...
        's:a1 s:a2 s:mu1 s:mu2 s:mu_central|a1 a2 mu1 mu2 mu_central';
    rows.moment_of_inertia = 'n m:mu a:pos|mu pos';
    rows.moment_of_inertia_rate = 'n m:mu a:pos a:vel|mu pos vel';
    rows.inertia_tensor = 'n m:mu a:pos|mu pos';
    rows.kepler_drift = 's:gm s:dt x:pos x:vel|gm pos vel dt';
    rows.wisdom_holman = ['n s:dt i:steps m:mu a:pos a:vel a:acc a:jpos a:jvel|' ...
        'mu pos vel acc jpos jvel dt steps'];
    rows.leapfrog_kdk_compensated = ...
        ['n s:softening s:dt i:steps m:mu a:pos a:vel a:acc a:pos_c a:vel_c|' ...
        'mu pos vel acc pos_c vel_c softening dt steps'];
    rows.pair_semi_major_axis = 's:mu_pair x:dr x:dv|mu_pair dr dv';
    rows.pair_eccentricity = 's:mu_pair x:dr x:dv|mu_pair dr dv';
    rows.min_pair_period = 'n m:mu a:pos a:vel|mu pos vel';
end

function code = translate_status(name, status, detail)
    % TRANSLATE_STATUS  Logical argument positions become C positions with lengths.
    code = status;
    if status < 256
        return
    end
    special = strcmp(name, 'kepler_drift') || strcmp(name, 'wisdom_holman');
    if ~(special || strcmp(name, 'leapfrog_kdk_compensated'))
        return
    end
    [tokens, publics] = layout_of(name);
    kinds = token_kinds(tokens);
    index = floor(status / 256);
    if index < 1 || index > numel(publics) || ~strcmp(publics{index}, detail)
        error('%s: inconsistent native logical argument %s', name, detail);
    end
    position = 0;
    for k = 1:numel(publics)
        if strcmp(publics{k}, detail)
            code = mod(status, 256) + 256 * (position + 1);
            return
        end
        position = position + slot_width(kinds.(publics{k}));
    end
end

function kinds = token_kinds(tokens)
    % TOKEN_KINDS  Map each public name to its wire kind letter.
    kinds = struct();
    for k = 1:numel(tokens)
        if strcmp(tokens{k}, 'n')
            continue
        end
        parts = strsplit(tokens{k}, ':');
        kinds.(parts{2}) = parts{1};
    end
end

function width = slot_width(kind)
    % SLOT_WIDTH  C parameters: a body array is the pointer plus its length.
    if strcmp(kind, 'm') || strcmp(kind, 'a')
        width = 2;
    else
        width = 1;
    end
end

function missing = missing_names(seen)
    % MISSING_NAMES  Bound functions with no f64 line or no f32 line.
    names = ricemath_nbody_mex('functions');
    missing = {};
    for k = 1:numel(names)
        missing = note_missing(missing, seen, 'f64', names{k});
        missing = note_missing(missing, seen, 'f32', names{k});
    end
end

function missing = note_missing(missing, seen, precision, name)
    % NOTE_MISSING  Record one precision of one function when it has no line.
    if ~isfield(seen, [precision '_' name])
        missing{end + 1} = [precision ' ' name];
    end
end

%!test
%! % Given RICEMATH_NBODY_RESULTS unset, replay fails and names that variable.
%! old = getenv('RICEMATH_NBODY_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_NBODY_RESULTS');
%!   failed = false;
%!   try
%!     replay_file();
%!   catch thrown
%!     failed = ~isempty(strfind(thrown.message, 'RICEMATH_NBODY_RESULTS'));
%!   end
%!   assert(failed);
%! unwind_protect_cleanup
%!   if isempty(old)
%!     setenv('RICEMATH_NBODY_RESULTS');
%!   else
%!     setenv('RICEMATH_NBODY_RESULTS', old);
%!   end
%! end_unwind_protect

%!test
%! % A dash field is none, not a hex number.
%! assert(isempty(decode_bits('-')));

%!test
%! % Given fixture results, every R line matches status, bits and detail.
%! report = replay_file();
%! printf('replayed %d lines; %d differences; end %d; missing %d\n', ...
%!   report.rows, report.errors, report.end_count, numel(report.missing));
%! show = min(10, numel(report.differences));
%! for k = 1:show
%!   printf('%s\n', report.differences{k});
%! end
%! for k = 1:min(10, numel(report.missing))
%!   printf('missing %s\n', report.missing{k});
%! end
%! assert(report.errors, 0);
%! assert(report.rows, report.end_count);
%! assert(isempty(report.missing));
