function test_x13()
    % TEST_X13  Tree, tiled and unit function tests, run through run_tests().
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!function v = bits(field)
%! v = arrayfun(@(i) hex2num(field(16 * i - 15:16 * i)), 1:(numel(field) / 16));
%!endfunction

%!function rows = native_rows()
%! % The 12 native rows of the wasm example x13_results, named by RICEMATH_NBODY_X13.
%! path = getenv('RICEMATH_NBODY_X13');
%! assert(~isempty(path), 'RICEMATH_NBODY_X13 is not set: it must name the x13_results rows');
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! rows = cell(numel(lines), 4);
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   clean = @(s) bits(strrep(s, ',', ''));
%!   rows(k, :) = {str2double(f{1}), f{2}, clean(f{3}), clean(f{4})};
%! end
%!endfunction

%!function got = run_row(kind, a, cls)
%! c = @(x) cast(x, strrep(strrep(cls, 'f64', 'double'), 'f32', 'single'));
%! if kind <= 1
%!   n = a(1);
%!   p = reshape(a(4 + n:end), 3, []).';
%!   if kind == 1
%!     r = ricemath.nbody.accelerations_tree_bh86(c(a(4:3 + n)), c(p), c(a(2)), c(a(3)));
%!   else
%!     r = ricemath.nbody.accelerations_tiled_nhp07(c(a(4:3 + n)), c(p), c(a(2)), a(3));
%!   end
%!   got = reshape(r.', 1, []);
%! elseif kind == 2
%!   u = ricemath.nbody.henon_units_hm86(c(a(1)), c(a(2)), c(a(3)));
%!   got = [u.length u.mass u.time];
%! elseif kind == 3
%!   n = a(1);
%!   m = @(lo, hi) c(reshape(a(lo:hi), 3, []).');
%!   u = ricemath.nbody.to_henon_hm86(c(a(2:1 + n)), m(2 + n, 1 + 4 * n), m(2 + 4 * n, 1 + 7 * n));
%!   got = [u.units.length u.units.mass u.units.time, reshape(u.mu, 1, []), ...
%!          reshape(u.pos.', 1, []), reshape(u.vel.', 1, [])];
%! else
%!   n = a(1);
%!   un = struct('length', c(a(2)), 'mass', c(a(3)), 'time', c(a(4)));
%!   pos = c(reshape(a(5:4 + 3 * n), 3, []).');
%!   vel = c(reshape(a(5 + 3 * n:4 + 6 * n), 3, []).');
%!   if kind == 4
%!     u = ricemath.nbody.to_physical(un, pos, vel);
%!   else
%!     u = ricemath.nbody.from_physical(un, pos, vel);
%!   end
%!   got = [reshape(u.pos.', 1, []), reshape(u.vel.', 1, [])];
%! end
%!endfunction

%!test
%! % Given the native rows of tree, tiled and unit functions, when each runs here, then bits are
%! % equal.
%! rows = native_rows();
%! assert(rows(:, 1), num2cell(repelem(0:5, 2).'));
%! for k = 1:size(rows, 1)
%!   cls = rows{k, 2};
%!   got = double(run_row(rows{k, 1}, rows{k, 3}, cls));
%!   assert(numel(got), numel(rows{k, 4}));
%!   assert(all(typecast(got, 'uint64') == typecast(rows{k, 4}, 'uint64')), 'row %d', k);
%! end

%!test
%! % Given the Barnes-Hut tree with theta 0, then it agrees with the direct sum to 1e-12.
%! mu = [1; 0.5; 0.25];
%! pos = [0 0 0; 1 0.1 0; -0.4 0.9 0.2];
%! d = ricemath.nbody.accelerations_tiled_nhp07(mu, pos, 0.01, 1);
%! t = ricemath.nbody.accelerations_tree_bh86(mu, pos, 0.01, 0);
%! assert(max(abs(d(:) - t(:))) < 1e-12 * max(abs(d(:))));

%!test
%! % Given single inputs, then the results are single; a round trip of units gives the start.
%! two = single([0 0 0; 1 0 0]);
%! s = ricemath.nbody.accelerations_tiled_nhp07(single([1; 2]), two, single(0), 4);
%! assert(class(s), 'single');
%! un = ricemath.nbody.henon_units_hm86(2, 3, 1.5);
%! pos = [0 0 0; 1 2 3];
%! vel = [0 1 0; 1 0 2];
%! a = ricemath.nbody.to_physical(un, pos, vel);
%! b = ricemath.nbody.from_physical(un, a.pos, a.vel);
%! assert(max(abs([b.pos(:); b.vel(:)] - [pos(:); vel(:)])) < 1e-12);

%!error id=ricemath:nbody:invalid_input ricemath.nbody.accelerations_tiled_nhp07([1;1], [0 0 0;1 0 0], 0, 0)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.henon_units_hm86(-1, 1, 1)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.accelerations_tree_bh86([1;1], [0 0 0], 0, 0.5)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.to_henon_hm86([1;1], [0 0 0;1 0 0], [0 0 0])
