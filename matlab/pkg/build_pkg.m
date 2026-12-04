function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build an Octave binary package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file)
    %   The MEX must be built for the target Octave and platform. No compilation occurs here.
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    out_dir = make_absolute_filename(out_dir);
    parent = canonicalize_file_name(fileparts(out_dir));
    if isempty(parent)
        error('ricemath:pkg:path', 'the output parent directory must exist');
    end
    [~, leaf] = fileparts(out_dir);
    out_dir = fullfile(parent, leaf);
    if exist(out_dir, 'dir')
        out_dir = canonicalize_file_name(out_dir);
    end
    if strcmp(out_dir, root) || strncmp(out_dir, [root, filesep], numel(root) + 1)
        error('ricemath:pkg:path', 'the output directory must be outside the checkout');
    end
    if ~exist(mex_file, 'file')
        error('ricemath:pkg:mex', 'the compiled MEX file is missing');
    end
    description = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\n]+)', 'tokens', 'once', 'lineanchors');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(cargo, '^version = "([^"]+)"', 'tokens', 'once', 'lineanchors');
    assert(strcmp(version{1}, core_version{1}), 'package and Cargo versions must agree');
    [status, listing] = system(sprintf('python3 -I "%s" --list', ...
                                       fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
    assert(status == 0, 'could not list the public functions');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-mie-', version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_mie_mex.', mexext()]));
    copyfile(fullfile(here, 'DESCRIPTION'), package);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'could not create INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-mie >> Mie scattering by homogeneous spheres\nMie functions\n');
    for fn = strsplit(strtrim(listing), "\n")
        fprintf(index, '  ricemath.mie.%s\n', fn{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, name, stage);
    clear cleanup;
end
