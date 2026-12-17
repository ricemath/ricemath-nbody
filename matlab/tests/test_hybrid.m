function test_hybrid()
    % TEST_HYBRID  Hybrid integrator tests, run through run_tests().
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!function b = db(rc)
%! b = two_bodies('double', rc);
%!endfunction

%!function b = two_bodies(cls, rc)
%! b = struct('mu', cast([1; 1e-5], cls), 'pos', cast([0 0 0; 1 0 0], cls), ...
%!            'vel', cast([0 0 0; 0 1 0], cls), 'r_crit', cast([rc; rc], cls));
%!endfunction

%!function worst = hybrid_error(method, steps, cls)
%! % Same case and reference file as tests/hybrid.rs: error at t = 6 against tests/data/hybrid.tsv.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! x = dlmread(fullfile(root, 'tests', 'data', 'hybrid.tsv'), '\t', 3, 0);
%! n = rows(x);
%! rc = 0.08;
%! if strcmp(method, 'none')
%!   rc = 1e-9;
%! end
%! b = struct('mu', cast(x(:, 2), cls), 'pos', cast([x(:, 3:4), zeros(n, 1)], cls), ...
%!            'vel', cast([x(:, 5:6), zeros(n, 1)], cls), 'r_crit', cast(rc * ones(n, 1), cls));
%! dt = cast(6 / steps, cls);
%! if strcmp(method, 'dll98')
%!   r = ricemath.nbody.hybrid_dll98(b, dt, steps, cast([4 3 0.5], cls));
%! else
%!   r = ricemath.nbody.hybrid_c99(b, dt, steps, 8);
%! end
%! got = double([r.pos(:, 1:2), r.vel(:, 1:2)]);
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
%! b = db(0.1);
%! r = ricemath.nbody.hybrid_c99(b, 0.1, 0, 8);
%! assert(r.pos, b.pos);
%! assert(r.vel, b.vel);
%! assert(size(r.close), [2 1]);
%! r = ricemath.nbody.hybrid_dll98(two_bodies('single', 0.1), single(0.1), 0, [2 3 0.5]);
%! assert(class(r.pos), 'single');
%! assert(class(r.vel), 'single');

%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99(db(0), 0.1, 1, 8)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99(db(0.1), NaN, 1, 8)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99(db(0.1), 0.1, 1, 0)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_dll98(db(0.1), 0.1, 1, [9 3 0.5])
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_dll98(db(0.1), 0.1, 1, [2 3 1])
%!error id=ricemath:nbody:invalid_input ricemath.nbody.hybrid_c99(struct('mu', 1), 0.1, 1, 8)
