function test_part1()
    % TEST_PART1  Tests of the MEX gateway and the wrappers of part 1; run them with run_tests.
    %
    % The gate runs them from the repository root. Expected values: the vector results are exact
    % integers and the circular orbit has eccentricity 0 by the mathematics; they are not
    % taken from a run of the Rust code (the host that wrote this file could not build it).
    %
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!test
%! % three functions of different modules give exact bits or values
%! assert(typecast(ricemath.nbody.dot([1; 2; 3], [4; 5; 6]), 'uint64'), typecast(32, 'uint64'));
%! c = ricemath.nbody.cross([1; 0; 0], [0; 1; 0]);
%! assert(typecast(c, 'uint64'), typecast([0; 0; 1], 'uint64'));
%! e = ricemath.nbody.pair_eccentricity(1, [1; 0; 0], [0; 1; 0]);
%! assert(e, 0);

%!test
%! % single input calls the _f32 export and gives single
%! r = ricemath.nbody.dot(single([1; 2; 3]), single([4; 5; 6]));
%! assert(class(r), 'single');
%! assert(r, single(32));

%!test
%! % broadcast keeps the shape of the input
%! r = ricemath.nbody.scale(2, [1 2; 3 4; 5 6]);
%! assert(size(r), [3 2]);
%! x = [1 2 3; 4 5 6];
%! w = ricemath.nbody.changeover_weight(x, 10);
%! assert(size(w), size(x));

%!error id=ricemath:nbody:invalid_input ricemath.nbody.add(ones(4, 1), ones(3, 1))

%!test
%! % the version of the library is the version of Cargo.toml
%! text = fileread('Cargo.toml');
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.nbody.version(), tok{1});

%!test
%! % every bound function has a wrapper file
%! names = ricemath_nbody_mex('functions');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   f = fullfile('matlab', 'generated', '+ricemath', '+nbody', [names{k} '.m']);
%!   assert(exist(f, 'file'), 2);
%! end
