function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Build the Octave package ricemath-nbody-<version>.tar.gz under out_dir.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    % Inputs: out_dir, a folder (made if missing); mex_file, the built MEX file.
    % Outputs: tarball, the path of the archive. The tree is never written.
    % Errors: an error if mex_file is missing.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(here);
    if ~exist(mex_file, 'file')
        error('ricemath:nbody:build_pkg', 'build_pkg: MEX file %s not found', mex_file);
    end
    text = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once'){1};
    name = ['ricemath-nbody-' version];
    stage = fullfile(out_dir, name);
    if ~exist(fullfile(stage, 'inst'), 'dir')
        mkdir(fullfile(stage, 'inst'));
    end
    inst = fullfile(stage, 'inst');
    copyfile(fullfile(root, 'src', '*.m'), inst);
    copyfile(fullfile(root, 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    names = ricemath_nbody_mex('functions');
    fprintf(fid, 'ricemath-nbody >> Rice math n-body\nn-body\n');
    for k = 1:numel(names)
        fprintf(fid, ' ricemath.nbody.%s\n', names{k});
    end
    fclose(fid);
    licence_dir = fileparts(root);
    copyfile(fullfile(licence_dir, 'LICENSE-MIT'), stage);
    copyfile(fullfile(licence_dir, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(licence_dir, 'LICENSE-APACHE'), stage);
    tarball = fullfile(out_dir, [name '.tar.gz']);
    tar([tarball(1:end - 3)], name, out_dir);
    gzip([tarball(1:end - 3)], out_dir);
    delete([tarball(1:end - 3)]);
end
