function helpers = test_yoshida6()
    % TEST_YOSHIDA6  Replay yoshida6 fixtures in place and test invalid input.
    % Copyright (c) 2026 Kevin J. Rice
    helpers = struct('replay', @replay_yoshida6);
end

function [rows, bad] = replay_yoshida6(file, eps_val, use_single)
    sys = load_systems();
    lines = data_lines(fullfile('tests', 'fixtures', file));
    cache = struct();
    rows = 0;
    bad = 0;
    for k = 2:numel(lines)
        f = strsplit(lines{k}, '\t');
        key = ['c_' regexprep(f{2}, '[^A-Za-z0-9_]', '_')];
        if ~isfield(cache, key)
            cache.(key) = run_case(sys.(f{4}), f{2}, f{3}, use_single);
        end
        rows = rows + 1;
        bad = bad + check_row(cache.(key), f, eps_val);
    end
end

function sys = load_systems()
    lines = data_lines(fullfile('tests', 'fixtures', 'systems.tsv'));
    sys = struct();
    for k = 2:numel(lines)
        f = strsplit(lines{k}, '\t');
        if strcmp(f{3}, '-')
            vals = zeros(0, 7);
        else
            nums = str2double(strsplit(f{3}, ','));
            vals = reshape(nums, 7, []).';
        end
        sys.(f{1}) = vals;
    end
end

function out = data_lines(path)
    raw = strsplit(fileread(path), '\n');
    out = {};
    for k = 1:numel(raw)
        line = strtrim(raw{k});
        if ~isempty(line) && line(1) ~= '#'
            out{end + 1} = line;
        end
    end
end

function res = run_case(bodies, label, args_str, use_single)
    parts = str2double(strsplit(args_str, ','));
    n = size(bodies, 1);
    mu = bodies(:, 1);
    pos = bodies(1:cut_len(label, 'short_pos', n), 2:4).';
    vel = bodies(1:cut_len(label, 'short_vel', n), 5:7).';
    acc = zeros(3, cut_len(label, 'short_acc', n));
    soft = parts(1);
    dt = parts(2);
    steps = parts(3);
    if use_single
        mu = single(mu);
        pos = single(pos(:));
        vel = single(vel(:));
        acc = single(acc(:));
        soft = single(soft);
        dt = single(dt);
        steps = single(steps);
    else
        pos = pos(:);
        vel = vel(:);
        acc = acc(:);
    end
    [out, err] = ricemath.nbody.yoshida6(mu, pos, vel, acc, soft, dt, steps);
    if isempty(err)
        p = reshape(double(out(1:3 * n)), 3, n);
        v = reshape(double(out(3 * n + 1:6 * n)), 3, n);
        flat = reshape([p; v], 1, []);
        res = struct('ok', true, 'vals', flat, 'err', []);
    else
        res = struct('ok', false, 'vals', [], 'err', err);
    end
end

function m = cut_len(label, tag, n)
    if strcmp(label, tag)
        m = n - 1;
    else
        m = n;
    end
end

function bad = check_row(res, f, eps_val)
    err_spec = f{6};
    if ~strcmp(err_spec, '-')
        want_kind = 2;
        if strncmp(err_spec, 'InvalidInput', 12)
            want_kind = 1;
        end
        bad = double(res.ok || mod(res.err.status, 256) ~= want_kind);
    else
        idx = str2double(f{5}) + 1;
        o = str2double(f{7});
        scale = str2double(f{8});
        k_val = str2double(f{9});
        bad = double(~res.ok || abs(res.vals(idx) - o) > k_val * eps_val * scale);
    end
end

%!shared replay_yoshida6
%! h = test_yoshida6();
%! replay_yoshida6 = h.replay;

%!test
%! % Given yoshida6.tsv, when replayed in f64, then all 186 rows meet their bound.
%! [rows, bad] = replay_yoshida6('yoshida6.tsv', 2 ^ -52, false);
%! assert(rows, 186);
%! assert(bad, 0);

%!test
%! % Given yoshida6_f32.tsv, when replayed in f32, then all 186 rows meet their bound.
%! [rows, bad] = replay_yoshida6('yoshida6_f32.tsv', 2 ^ -23, true);
%! assert(rows, 186);
%! assert(bad, 0);

%!test
%! % Given a negative softening, when yoshida6 runs, then it returns InvalidInput for softening.
%! [~, err] = ricemath.nbody.yoshida6([1; 0.001], [0; 0; 0; 1; 0; 0], ...
%!   [0; 0; 0; 0; 1; 0], zeros(6, 1), -1, 0.01, 1);
%! assert(~isempty(err));
%! assert(mod(err.status, 256), 1);
%! assert(err.field, 'softening');
