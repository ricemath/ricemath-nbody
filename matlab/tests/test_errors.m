function test_errors()
    % TEST_ERRORS  Both output forms preserve C errors and Rust Display messages.
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!test
%! % Given invalid eccentricity, both forms report the identified C argument.
%! [result, err] = ricemath.nbody.hill_radius(1, 1, 1, 1);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'e');
%! assert(err.reason, 'must be finite, at least 0 and below 1');
%! assert(err.message, ['invalid input e: ' err.reason]);
%! caught = false;
%! try
%!   result = ricemath.nbody.hill_radius(1, 1, 1, 1);
%! catch thrown
%!   caught = strcmp(thrown.identifier, 'ricemath:nbody:invalid_input');
%!   assert(thrown.message, err.message);
%! end
%! assert(caught);

%!test
%! % Given coincident bodies without softening, both forms report no value.
%! [result, err] = ricemath.nbody.energy([1; 1], zeros(6, 1), zeros(6, 1), 0);
%! assert(isempty(result));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(isempty(err.field));
%! assert(err.reason, 'two bodies at the same position and softening 0');
%! assert(err.message, ['no value: ' err.reason]);
%! caught = false;
%! try
%!   result = ricemath.nbody.energy([1; 1], zeros(6, 1), zeros(6, 1), 0);
%! catch thrown
%!   caught = strcmp(thrown.identifier, 'ricemath:nbody:no_value');
%!   assert(thrown.message, err.message);
%! end
%! assert(caught);

%!test
%! % Given a successful call, the second output is empty.
%! [result, err] = ricemath.nbody.hill_radius(1, 0, 0, 1);
%! assert(result, 0);
%! assert(isempty(err));
