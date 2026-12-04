function test_shapes()
    % TEST_SHAPES  Slice and buffer binding tests, run through run_tests().
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!test
%! % Expected bits recorded from a direct Rust stages::kick run for these inputs.
%! expected = hex2num(['4008000000000000'; '4012000000000000'; '4018000000000000']);
%! for name = {'kick', 'drift'}
%!   fun = str2func(['ricemath.nbody.' name{1}]);
%!   for cls = {'double', 'single'}
%!     out = fun(cast([1; 2; 3], cls{1}), cast([4; 5; 6], cls{1}), 0.5);
%!     assert(size(out), [3 1]);
%!     assert(num2hex(out), num2hex(cast(expected, cls{1})));
%!   end
%! end
%!error id=ricemath:nbody:invalid_input ricemath.nbody.kick(ones(4, 1), ones(3, 1), 1)

%!function values = decode_bits(text)
%! parts = strsplit(text, ',');
%! values = hex2num(char(parts));
%!endfunction

%!test
%! % Expected bits come from one native Rust fixture_results run made by the gate.
%! lines = strsplit(fileread(getenv('RICEMATH_NBODY_RESULTS')), '\n');
%! names = {'accelerations', 'energy', 'momentum', 'angular_momentum', ...
%!          'center_of_mass', 'to_center_of_mass_frame', 'min_free_fall_time', ...
%!          'min_crossing_time', 'virial_ratio', 'leapfrog_kdk', 'leapfrog_dkd', ...
%!          'yoshida4', 'triple_jump6', 'triple_jump8', 'suzuki4', 'suzuki6', ...
%!          'to_jacobi', 'from_jacobi', 'closest_pair', 'moment_of_inertia', ...
%!          'moment_of_inertia_rate', 'inertia_tensor', 'min_pair_period', ...
%!          'wisdom_holman', 'leapfrog_kdk_compensated'};
%! seen = zeros(numel(names), 2);
%! for row = 1:numel(lines)
%!   f = strsplit(lines{row}, '\t');
%!   if numel(f) < 8 || ~strcmp(f{7}, '0')
%!     continue;
%!   end
%!   ix = find(strcmp(names, f{3}), 1);
%!   precision = 1 + strcmp(f{2}, 'f32');
%!   if isempty(ix) || seen(ix, precision)
%!     continue;
%!   end
%!   a = decode_bits(f{5});
%!   expected = decode_bits(f{6});
%!   n = a(1);
%!   settings = 0;
%!   if any(strcmp(f{3}, {'accelerations', 'energy', 'virial_ratio'}))
%!     settings = 1;
%!   elseif any(strcmp(f{3}, names(10:16))) || strcmp(f{3}, names{25})
%!     settings = 3;
%!   elseif strcmp(f{3}, 'wisdom_holman')
%!     settings = 2;
%!   end
%!   scalar_args = num2cell(a(2:1 + settings).');
%!   a = a(2 + settings:end);
%!   args = {};
%!   if ~any(strcmp(f{3}, {'closest_pair', 'min_crossing_time'}))
%!     args{end + 1} = a(1:n);
%!     a = a(n + 1:end);
%!   end
%!   while ~isempty(a)
%!     args{end + 1} = a(1:3 * n);
%!     a = a(3 * n + 1:end);
%!   end
%!   args = [args, scalar_args];
%!   if precision == 2
%!     args = cellfun(@single, args, 'UniformOutput', false);
%!     expected = single(expected);
%!     bits = 'uint32';
%!   else
%!     bits = 'uint64';
%!   end
%!   fun = str2func(['ricemath.nbody.' f{3}]);
%!   original = args;
%!   actual = fun(args{:});
%!   assert(size(actual), [numel(expected), 1]);
%!   assert(typecast(actual, bits), typecast(expected, bits));
%!   assert(isequaln(args, original));
%!   bad = 1 + ~any(strcmp(f{3}, {'closest_pair', 'min_crossing_time'}));
%!   args{bad} = ones(4, 1, class(args{bad}));
%!   caught = false;
%!   try
%!     fun(args{:});
%!   catch err
%!     caught = strcmp(err.identifier, 'ricemath:nbody:invalid_input');
%!   end
%!   assert(caught);
%!   seen(ix, precision) = 1;
%! end
%! assert(all(seen(:)));

%!test
%! for name = {'kick', 'drift'}
%!   fun = str2func(['ricemath.nbody.' name{1}]);
%!   assert(size(fun([], [], 1)), [0 1]);
%!   assert(fun([1 2 3 4 5 6], [0 0 0], 1), [1; 2; 3; 4; 5; 6]);
%! end
%!error id=ricemath:nbody:invalid_input ricemath.nbody.energy([1; 2], ones(3, 1), ones(6, 1), 0)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.momentum([], [])
%!error id=ricemath:nbody:invalid_input ricemath.nbody.drift(ones(4, 1), ones(3, 1), 1)
%!error id=ricemath:nbody:invalid_input ricemath.nbody.closest_pair(ones(2, 3))

%!test
%! r = [2; 0; 0]; z = zeros(3, 1); v = [-1; 0; 0];
%! assert(ricemath.nbody.linear_collision_time(z, z, r, v, 1, 4), [1; 1]);
%! assert(ricemath.nbody.linear_collision_time(z, z, r, -v, 1, 4), [0; 0]);
%! for steps = [-1, 0.5, NaN, Inf, 2^32]
%!   caught = false;
%!   try
%!     ricemath.nbody.leapfrog_kdk(1, z, z, z, 0, 0, steps);
%!   catch err
%!     caught = strcmp(err.identifier, 'ricemath:nbody:invalid_input');
%!   end
%!   assert(caught);
%! end
