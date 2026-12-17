function test_hybrid()
    % TEST_HYBRID  Hybrid integrator tests, run through run_tests().
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!function worst = hybrid_error(method, steps, cls)
%! % Same case and reference file as tests/hybrid.rs: error at t = 6 against tests/data/hybrid.tsv.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! x = dlmread(fullfile(root, 'tests', 'data', 'hybrid.tsv'), '\t', 3, 0);
%! n = rows(x);
%! mu = cast(x(:, 2), cls);
%! pos = cast([x(:, 3:4), zeros(n, 1)], cls);
%! vel = cast([x(:, 5:6), zeros(n, 1)], cls);
%! rc = cast(0.08 * ones(n, 1), cls);
%! dt = cast(6 / steps, cls);
%! switch method
%!   case 'c99'
%!     [pos, vel] = ricemath.nbody.hybrid_c99(mu, pos, vel, rc, dt, steps, 8);
%!   case 'dll98'
%!     [pos, vel] = ricemath.nbody.hybrid_dll98(mu, pos, vel, rc, dt, steps, 4, 3, cast(0.5, cls));
%!   otherwise
%!     rc = cast(1e-9 * ones(n, 1), cls);
%!     [pos, vel] = ricemath.nbody.hybrid_c99(mu, pos, vel, rc, dt, steps, 1);
%! end
%! got = double([pos(:, 1:2), vel(:, 1:2)]);
%! worst = max(max(abs(got - x(:, 7:10))));
%!endfunction

%!test
%! % Given an encounter at 0.02, when each method switches, then it matches the reference.
%! plain = hybrid_error('none', 60, 'double');
%! for method = {'c99', 'dll98'}
%!   coarse = hybrid_error(method{1}, 60, 'double');
%!   fine = hybrid_error(method{1}, 240, 'double');
%!   assert(coarse < 5e-5 && 3 * coarse < plain && fine < 3e-6 && fine < coarse / 2);
%!   assert(hybrid_error(method{1}, 60, 'single') < 1e-4);
%! end

%!test
%! % Given zero steps, then the state is kept and the types and shapes are those of the input.
%! pos = [0 0 0; 1 0 0];
%! vel = [0 0 0; 0 1 0];
%! [p, v, c] = ricemath.nbody.hybrid_c99([1; 1e-5], pos, vel, [0.1; 0.1], 0.1, 0, 8);
%! assert(p, pos);
%! assert(v, vel);
%! assert(size(c), [2 1]);
%! [p, v] = ricemath.nbody.hybrid_dll98(single([1; 1e-5]), single(pos), single(vel), ...
%!                                      single([0.1; 0.1]), single(0.1), 0, 2, 3, single(0.5));
%! assert(class(p), 'single');
%! assert(class(v), 'single');

%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99([1; 1e-5], zeros(2, 3), zeros(2, 3), [0; 0], 0.1, 1, 8)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99([1; 1e-5], zeros(2, 3), zeros(2, 3), [0.1; 0.1], NaN, 1, 8)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99([1; 1e-5], zeros(2, 3), zeros(2, 3), [0.1; 0.1], 0.1, 1, 0)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_dll98([1; 1e-5], zeros(2, 3), zeros(2, 3), [0.1; 0.1], 0.1, 1, 9, 3, 0.5)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_dll98([1; 1e-5], zeros(2, 3), zeros(2, 3), [0.1; 0.1], 0.1, 1, 2, 3, 1)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99([1; 1e-5], zeros(3, 3), zeros(2, 3), [0.1; 0.1], 0.1, 1, 8)
