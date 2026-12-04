function out = add(a, b)
    % ADD  Rice math n-body function add (C export rm_nbody_add).
    %
    %   out = ricemath.nbody.add(a, b)
    %
    % Inputs (real; scalars broadcast; a single input calls the _f32 export and gives single):
    %   a  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    %   b  a real 3-by-N array, one vector per column; use one consistent set of units, with mu = G m.
    % Outputs:
    %   out  3 value(s) per call; shape of the input kept for one value, else 3-by-N.
    % Errors:
    %   ricemath:nbody:<kind name> with the detail text of the C library.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_nbody_call('add', a, b);
end
