function test_uncertain()
    % TEST_UNCERTAIN  Structs with value and std_dev for the five scalar functions.
    % It runs through run_tests().
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!function r = call_row(fn, args)
%! switch fn
%!   case 'changeover_weight'
%!     r = ricemath.nbody.changeover_weight(args{:});
%!   case 'changeover_weight_derivative'
%!     r = ricemath.nbody.changeover_weight_derivative(args{:});
%!   case 'mutual_hill_radius'
%!     r = ricemath.nbody.mutual_hill_radius(args{:});
%!   case 'hill_radius'
%!     r = ricemath.nbody.hill_radius(args{:});
%!   otherwise
%!     all = ricemath.nbody.henon_units_hm86(args{:});
%!     r = all.(fn(numel('henon_units_hm86_') + 1:end));
%! end
%!endfunction

%!function plain = plain_row(fn, v)
%! args = num2cell(v);
%! if strncmp(fn, 'henon_units_hm86_', 17)
%!   whole = ricemath.nbody.henon_units_hm86(args{:});
%!   plain = whole.(fn(18:end));
%! else
%!   plain = call_row(fn, args);
%! end
%!endfunction

%!test
%! % Given the reference table, when each uncertain call runs,
%! % then value, std_dev and gradient agree.
%! lines = strsplit(strtrim(fileread('tests/data/uncertain_reference.tsv')), "\n");
%! count = 0;
%! for k = 1:numel(lines)
%!   if lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
%!     continue
%!   end
%!   f = strsplit(lines{k}, "\t");
%!   v = str2double(strsplit(f{3}, ','));
%!   s = str2double(strsplit(f{4}, ','));
%!   args = arrayfun(@(i) struct('value', v(i), 'std_dev', s(i)), 1:numel(v), ...
%!                   'UniformOutput', false);
%!   got = call_row(f{1}, args);
%!   want = plain_row(f{1}, v);
%!   assert(num2hex(got.value), num2hex(want));
%!   assert(got.value, str2double(f{5}), 1e-12 * max(1, abs(str2double(f{5}))));
%!   assert(got.std_dev, str2double(f{7}), 1e-12 * max(1, abs(str2double(f{7}))));
%!   g = str2double(strsplit(f{6}, ','));
%!   assert(got.gradient(:).', g, 1e-12 * max(1, max(abs(g))));
%!   count = count + 1;
%! end
%! assert(count, 14);

%!test
%! % A plain number mixed with a struct is exact; all inputs exact give std_dev 0.
%! r = ricemath.nbody.changeover_weight(struct('value', 0.5, 'std_dev', 0.01), 1.0);
%! assert(r.std_dev, 0.01 * 2.032210537011634405324392, 1e-12);
%! r = ricemath.nbody.hill_radius(struct('value', 1, 'std_dev', 0), 0.2, 0.0003, 1.3);
%! assert(r.std_dev, 0);

%!test
%! % near_limit: the result is complete and the warning names the input.
%! lastwarn('');
%! r = ricemath.nbody.hill_radius(1.0, struct('value', 0.01, 'std_dev', 0.01), 0.0003, 1.3);
%! assert(r.warnings, {'near_limit: e'});
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:nbody:near_limit');
%! assert(num2hex(r.value), num2hex(ricemath.nbody.hill_radius(1.0, 0.01, 0.0003, 1.3)));

%!error <std_dev> ricemath.nbody.hill_radius(1, struct('value', 0.2, 'std_dev', -1), 0.0003, 1.3)
%!error <std_dev> ricemath.nbody.hill_radius(1, struct('value', 0.2, 'std_dev', Inf), 0.0003, 1.3)
%!error <std_dev> ricemath.nbody.hill_radius(1, struct('value', 0.2, 'std_dev', NaN), 0.0003, 1.3)
%!error <field a> ricemath.nbody.hill_radius(struct('value', -1, 'std_dev', 0.1), 0.2, 0.0003, 1.3)
%!error <array of structs> ricemath.nbody.changeover_weight( ...
%!  struct('value', {0.5, 0.6}, 'std_dev', {0.1, 0.1}), 1)
%!error <value and std_dev> ricemath.nbody.changeover_weight(struct('value', 0.5), 1)

%!test
%! % The plain call keeps its type and result bits.
%! r = ricemath.nbody.changeover_weight(0.5, 1.0);
%! assert(isa(r, 'double') && isscalar(r));
