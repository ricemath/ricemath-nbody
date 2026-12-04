function test_shapes()
    % TEST_SHAPES  Slice and buffer binding tests, run through run_tests().
    % Copyright (c) 2026 Kevin J. Rice
    disp("run this file through run_tests()");
end

%!test
%! out = ricemath.nbody.kick([1; 2; 3], [4; 5; 6], 0.5);
%! assert(size(out), [3 1]);
%! assert(typecast(out, "uint64"), typecast([3; 4.5; 6], "uint64"));
%!error id=ricemath:nbody:invalid_input ricemath.nbody.kick(ones(4, 1), ones(3, 1), 1)
