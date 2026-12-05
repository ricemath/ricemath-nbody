function test_pkg()
    % TEST_PKG  Build the Octave package, install it under a temporary prefix and call it.
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!test
%! root = tempname();
%! mkdir(root);
%! cleanup = onCleanup(@() rmdir(root, "s"));
%! mexf = which('ricemath_nbody_mex');
%! assert(~isempty(mexf));
%! old_path = path();
%! restore = onCleanup(@() path(old_path));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! tarball = build_pkg(fullfile(root, 'out'), mexf);
%! assert(exist(tarball, 'file'), 2);
%! prefix = fullfile(root, 'prefix');
%! mkdir(prefix);
%! pkg('prefix', prefix, fullfile(root, 'arch'));
%! pkg('local_list', fullfile(root, 'octave_packages'));
%! rmpath(fullfile(pwd(), 'matlab', 'src'));
%! rmpath(fullfile(pwd(), 'matlab', 'generated'));
%! rmpath(fileparts(mexf));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-nbody');
%! assert(ricemath.nbody.dot([1; 2; 3], [4; 5; 6]), 32);
%! pkg('unload', 'ricemath-nbody');
%! pkg('uninstall', 'ricemath-nbody');
