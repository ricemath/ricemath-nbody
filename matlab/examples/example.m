% EXAMPLE  Typical calls of the ricemath.nbody functions and one error in the two-output form.
%
% Copyright (c) 2026 Kevin J. Rice
d = ricemath.nbody.dot([1; 2; 3], [4; 5; 6]);
fprintf('dot = %.12g\n', d);
c = ricemath.nbody.cross([1; 0; 0], [0; 1; 0]);
fprintf('cross = %.12g %.12g %.12g\n', c);
n = ricemath.nbody.norm([3; 4; 0]);
fprintf('norm = %.12g\n', n);
e = ricemath.nbody.pair_eccentricity(1, [1; 0; 0], [0; 1; 0]);
fprintf('eccentricity = %.12g\n', e);
[~, err] = ricemath.nbody.hill_radius(1, 1, 1, 1);
fprintf('status = %d, kind = %s\n', err.status, err.kind_name);
fprintf('message = %s\n', err.message);
